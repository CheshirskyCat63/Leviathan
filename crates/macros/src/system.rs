//! System contract attribute macro.
//!
//! Minimal `#[system(...)]` macro for first vertical slice.
//! Generates `SystemDescriptor` from attribute metadata.

use proc_macro2::TokenStream as TokenStream2;
use quote::quote;
use syn::{
    parse::{Parse, ParseStream},
    punctuated::Punctuated,
    spanned::Spanned,
    Ident, ItemFn, LitBool, LitStr, Token, Type,
};

/// Parsed system attribute arguments.
///
/// Frozen subset for first slice:
/// - phase: execution phase
/// - reads: component types to read
/// - writes: component types to write
/// - parallel: can run in parallel
/// - hot: on hot path
struct SystemArgs {
    phase: LitStr,
    reads: Vec<Type>,
    writes: Vec<Type>,
    parallel: Option<LitBool>,
    hot: Option<LitBool>,
}

impl Parse for SystemArgs {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let mut phase = None;
        let mut reads = Vec::new();
        let mut writes = Vec::new();
        let mut parallel = None;
        let mut hot = None;

        let args: Punctuated<SystemArg, Token![,]> =
            input.parse_terminated(SystemArg::parse, Token![,])?;

        for arg in args {
            match arg {
                SystemArg::Phase(p) => {
                    if phase.is_some() {
                        return Err(syn::Error::new(
                            p.span(),
                            "duplicate `phase` argument",
                        ));
                    }
                    phase = Some(p);
                }
                SystemArg::Reads(types) => {
                    if !reads.is_empty() {
                        return Err(syn::Error::new(
                            types.span(),
                            "duplicate `reads` argument",
                        ));
                    }
                    reads = types.into_iter().collect();
                }
                SystemArg::Writes(types) => {
                    if !writes.is_empty() {
                        return Err(syn::Error::new(
                            types.span(),
                            "duplicate `writes` argument",
                        ));
                    }
                    writes = types.into_iter().collect();
                }
                SystemArg::Parallel(b) => {
                    if parallel.is_some() {
                        return Err(syn::Error::new(
                            b.span(),
                            "duplicate `parallel` argument",
                        ));
                    }
                    parallel = Some(b);
                }
                SystemArg::Hot(b) => {
                    if hot.is_some() {
                        return Err(syn::Error::new(
                            b.span(),
                            "duplicate `hot` argument",
                        ));
                    }
                    hot = Some(b);
                }
            }
        }

        let phase = phase.ok_or_else(|| {
            syn::Error::new(
                proc_macro2::Span::call_site(),
                "missing required `phase` argument",
            )
        })?;

        Ok(SystemArgs {
            phase,
            reads,
            writes,
            parallel,
            hot,
        })
    }
}

/// Individual argument in the system attribute.
enum SystemArg {
    Phase(LitStr),
    Reads(Punctuated<Type, Token![,]>),
    Writes(Punctuated<Type, Token![,]>),
    Parallel(LitBool),
    Hot(LitBool),
}

impl Parse for SystemArg {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let ident: Ident = input.parse()?;
        input.parse::<Token![=]>()?;

        match ident.to_string().as_str() {
            "phase" => {
                let lit: LitStr = input.parse()?;
                Ok(SystemArg::Phase(lit))
            }
            "reads" => {
                let content;
                syn::bracketed!(content in input);
                let types: Punctuated<Type, Token![,]> =
                    content.parse_terminated(Type::parse, Token![,])?;
                Ok(SystemArg::Reads(types))
            }
            "writes" => {
                let content;
                syn::bracketed!(content in input);
                let types: Punctuated<Type, Token![,]> =
                    content.parse_terminated(Type::parse, Token![,])?;
                Ok(SystemArg::Writes(types))
            }
            "parallel" => {
                let lit: LitBool = input.parse()?;
                Ok(SystemArg::Parallel(lit))
            }
            "hot" => {
                let lit: LitBool = input.parse()?;
                Ok(SystemArg::Hot(lit))
            }
            other => Err(syn::Error::new(
                ident.span(),
                format!("unknown argument `{}`", other),
            )),
        }
    }
}

/// Parse phase string to Phase enum.
fn parse_phase(phase_str: &str, span: proc_macro2::Span) -> syn::Result<TokenStream2> {
    match phase_str {
        "pre_update" => Ok(quote! { engene_runtime_contract::Phase::PreUpdate }),
        "update" => Ok(quote! { engene_runtime_contract::Phase::Update }),
        "post_update" => Ok(quote! { engene_runtime_contract::Phase::PostUpdate }),
        "simulation" => Ok(quote! { engene_runtime_contract::Phase::Simulation }),
        "render" => Ok(quote! { engene_runtime_contract::Phase::Render }),
        other => Err(syn::Error::new(
            span,
            format!(
                "invalid phase `{}`, expected one of: pre_update, update, post_update, simulation, render",
                other
            ),
        )),
    }
}

/// Generate access descriptors from component types.
fn generate_access_descriptors(
    types: &[Type],
    access_kind: TokenStream2,
) -> Vec<TokenStream2> {
    types
        .iter()
        .map(|ty| {
            quote! {
                engene_runtime_contract::AccessDescriptor::new(
                    std::any::TypeId::of::<#ty>(),
                    std::any::type_name::<#ty>(),
                    #access_kind,
                )
            }
        })
        .collect()
}

/// Expand the system attribute macro.
pub fn expand_system(args: TokenStream2, item: TokenStream2) -> syn::Result<TokenStream2> {
    let args: SystemArgs = syn::parse2(args)?;
    let item_fn: ItemFn = syn::parse2(item)?;

    // Get function name for SystemId
    let fn_ident = &item_fn.sig.ident;
    let fn_name_str = fn_ident.to_string();

    // Parse phase
    let phase = parse_phase(&args.phase.value(), args.phase.span())?;

    // Generate read access descriptors
    let read_accesses = generate_access_descriptors(
        &args.reads,
        quote! { engene_runtime_contract::AccessKind::Read },
    );

    // Generate write access descriptors
    let write_accesses = generate_access_descriptors(
        &args.writes,
        quote! { engene_runtime_contract::AccessKind::Write },
    );

    // Parse boolean flags
    let parallel = args
        .parallel
        .map(|b| b.value)
        .unwrap_or(false);

    let hot = args
        .hot
        .map(|b| b.value)
        .unwrap_or(false);

    // Generate descriptor function name
    let descriptor_fn_ident = syn::Ident::new(
        &format!("{}_descriptor", fn_ident.to_string()),
        fn_ident.span(),
    );

    // Generate the expanded code
    let expanded = quote! {
        #item_fn

        /// Returns the system descriptor for this system.
        pub fn #descriptor_fn_ident() -> engene_runtime_contract::SystemDescriptor {
            let id = engene_runtime_contract::SystemId::new(
                std::any::TypeId::of::<fn()>(),
                #fn_name_str,
            );

            let reads = vec![
                #(#read_accesses),*
            ];

            let writes = vec![
                #(#write_accesses),*
            ];

            engene_runtime_contract::SystemDescriptor::new(
                id,
                #phase,
                reads,
                writes,
                #parallel,
                #hot,
            )
        }
    };

    Ok(expanded)
}

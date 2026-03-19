//! Leviathan Macros
//!
//! Procedural macros for Leviathan.

use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, DeriveInput};

mod system;

/// Derive macro for Protocol trait
#[proc_macro_derive(Protocol)]
pub fn derive_protocol(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;
    
    let expanded = quote! {
        impl leviathan_protocol::Protocol for #name {
            fn identity() -> leviathan_protocol::ProtocolIdentity {
                leviathan_protocol::ProtocolIdentity::new(
                    module_path!(),
                    stringify!(#name)
                )
            }
            
            fn version() -> leviathan_protocol::SemanticVersion {
                leviathan_protocol::SemanticVersion::new(1, 0, 0)
            }
            
            fn category() -> leviathan_protocol::Category {
                leviathan_protocol::Category::Command
            }
        }
    };
    
    TokenStream::from(expanded)
}

/// System contract attribute macro.
///
/// Generates a descriptor function for the system.
///
/// # Frozen Subset (First Slice)
/// - `phase`: Execution phase (required)
/// - `reads`: Component types to read
/// - `writes`: Component types to write
/// - `parallel`: Can run in parallel (default: false)
/// - `hot`: On hot path (default: false)
///
/// # Example
/// ```ignore
/// #[system(
///     phase = "simulation",
///     reads = [Position, Velocity],
///     writes = [CollisionCache],
///     parallel = true,
///     hot = true,
/// )]
/// fn physics_step() {
///     // system logic
/// }
///
/// // Generates:
/// pub fn physics_step_descriptor() -> SystemDescriptor { ... }
/// ```
///
/// # Usage
/// ```ignore
/// let descriptor = physics_step_descriptor();
/// registry.register(descriptor).unwrap();
/// ```
///
/// # Out of Scope (Deferred)
/// - `before`/`after`: Ordering constraints
/// - `deterministic`: Determinism flag
/// - `domain`: Domain model
/// - `main_thread_only`: Thread constraint
/// - Auto-registration: No global magic
#[proc_macro_attribute]
pub fn system(args: TokenStream, item: TokenStream) -> TokenStream {
    match system::expand_system(args.into(), item.into()) {
        Ok(expanded) => TokenStream::from(expanded),
        Err(err) => TokenStream::from(err.to_compile_error()),
    }
}

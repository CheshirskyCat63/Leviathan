//! Leviathan Router
//!
//! Command routing and dispatch.

use std::collections::HashMap;

/// Route pattern
#[derive(Debug, Clone)]
pub struct Route {
    pub pattern: String,
    pub handler: String,
}

/// Routing table
pub struct RoutingTable {
    routes: HashMap<String, Route>,
}

impl RoutingTable {
    pub fn new() -> Self {
        Self { routes: HashMap::new() }
    }
    
    pub fn register(&mut self, pattern: impl Into<String>, handler: impl Into<String>) {
        let pattern = pattern.into();
        let handler = handler.into();
        self.routes.insert(pattern.clone(), Route { pattern, handler });
    }
    
    pub fn route(&self, command: &str) -> Option<&Route> {
        // TODO: Implement pattern matching
        self.routes.get(command)
    }
}

impl Default for RoutingTable {
    fn default() -> Self {
        Self::new()
    }
}

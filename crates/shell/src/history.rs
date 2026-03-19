//! Command history for Leviathan Shell.

/// Command history
pub struct History {
    commands: Vec<String>,
    max_size: usize,
}

impl History {
    pub fn new(max_size: usize) -> Self {
        Self {
            commands: Vec::new(),
            max_size,
        }
    }
    
    pub fn add(&mut self, command: String) {
        if self.commands.len() >= self.max_size {
            self.commands.remove(0);
        }
        self.commands.push(command);
    }
    
    pub fn get(&self, index: usize) -> Option<&String> {
        self.commands.get(index)
    }
    
    pub fn len(&self) -> usize {
        self.commands.len()
    }
}

impl Default for History {
    fn default() -> Self {
        Self::new(1000)
    }
}

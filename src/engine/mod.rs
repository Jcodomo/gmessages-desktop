//! Messaging engines. Today only the web engine exists; a native protocol
//! engine can implement the same trait later and the shell will not change.

pub mod web;

/// Events an engine sends back to the shell.
#[derive(Debug, Clone)]
pub enum EngineEvent {
    /// Page title changed (Google Messages shows unread count here).
    Title(String),
    /// Load this in-app URL in the main view.
    Load(String),
}

pub trait Engine {
    fn reload(&self);
    fn load(&self, url: &str);
}

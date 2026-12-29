//! `opensynth-api`: Open AI Router HTTP/JSON API + Env-Gated Debug Router.

pub mod command;
pub mod debug_router;
pub mod server;

pub use command::{CatalogModule, CommandProcessor, CommandResponse, GraphCommand, RenderStats};
pub use debug_router::{emit_callback, DebugConfig, DebugGate, DebugStatus};
pub use server::{start_server, ServerConfig, ServerHandle};

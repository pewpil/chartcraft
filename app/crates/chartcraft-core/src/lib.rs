//! ChartCraft core: document model, command registry, geometry and exporters.
//!
//! This crate has no GUI dependencies. The desktop app, command-line tool and
//! MCP server all use the same document model and command registry.

pub mod color;
pub mod commands;
pub mod data;
pub mod facilitation;
pub mod geometry;
pub mod geometry_extra;
pub mod history;
pub mod library;
pub mod io;
pub mod model;
pub mod render;
pub mod shapes_extra;
pub mod shapes_more;
pub mod templates_extra;
pub mod templates_business;
pub mod templates;

pub use commands::{command_specs, execute, CommandSpec};
pub use model::*;
pub use templates::{apply_template, sample_document, template_def, template_document, TEMPLATES};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const FORMAT_EXTENSION: &str = "chartcraft";

/// A friendly one-line description of the engine.
pub fn about() -> String {
    format!("ChartCraft core {VERSION}")
}

//! `fs-neutral-check`: no toolkit in the contracts and data of a repo (ADR 0009, safeguard 1; the contract of a component names no Blinc, egui, pixel unit ...).
//!
//! `fs-release check-neutral [dir]` scans the schema, the forms and the block files of a checkout (see [`scan::GLOBS`]) with three rules: T1 toolkit names,
//! T2 toolkit types and APIs, T3 toolkit units (`12px`; the contract's own `lpx` and `em` are allowed). Comments are free. Exceptions live in `.fs-rules.toml`
//! (`[[neutral.allow]] path, key (optional), reason`); an exception without `reason` is an error, an unused one a warning.
//!
//! Pattern: Strategy (one reader per kind of source: capnp, TOML; one rule per kind of toolkit leak; this file only declares modules and re-exports).

#![deny(missing_docs)]
#![warn(clippy::pedantic)]
#![allow(clippy::module_name_repetitions)]

mod allow;
mod capnp_reader;
mod cargo_rule;
pub mod cli;
mod finding;
mod mode;
mod reader;
pub mod rule;
pub mod scan;
mod toml_reader;

pub use allow::Allow;
pub use finding::Finding;
pub use mode::Mode;
pub use reader::{Reader, Token};
pub use scan::{scan, scan_with, Report};

//! Pattern: Facade (module list of the source gates; the rules are in `lock` and `manifest`, the command in `run`).

mod lock;
mod manifest;
mod model;
mod own;
mod run;

pub use model::{Finding, Gate, Kind, Mode};
pub use own::Own;
pub use run::{check, run, SourcesArgs};

pub mod arrangement;
pub mod catalog;
pub mod crystal;
pub mod contexts;
pub mod document;
pub mod draft_edit;
pub mod facet;
mod families;
pub mod frames;
pub mod history;
pub mod host_dataset;
pub mod incremental;
mod math;
pub mod matrix;
pub mod opened_link;
pub mod projection;
pub mod registry;
pub mod relation_forms;
mod relax;
mod solve;
pub mod span_edit;
pub mod table;

pub use opened_link::{
    OpenedLinkCompileError, OpenedLinkEntry, OpenedLinkLane, OpenedLinkScene, compile_opened_link,
    compile_opened_link_scope,
};
pub use registry::{
    ArrangementId, Disclosure, RegisterError, SolveError, Solver, SolverCapability, SolverRegistry,
    solve_via,
};
pub use incremental::{
    IncrementalReport, UnfoldError, count_edge_crossings, count_non_linked_overlaps,
    place_neighbors, unfold_corridor,
};
pub use relax::{Relaxation, relax, relax_holding, relax_incremental, relax_roles};
pub use solve::{pinned_instances, solve, solve_with};

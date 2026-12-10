//! The reports: what a diff adds (`diff`), the heaviest functions of a repo
//! (`repo`), per-file scores (`files`) and one diff under several policies
//! (`compare`).

mod compare;
mod diff;
mod file;
mod format;
mod git;
mod markdown;
mod parallel;
mod repo;
mod signals;

pub use compare::compare;
pub use diff::{diff, DiffOptions, DiffReport};
pub use git::repo_toplevel;
pub use repo::{files, repo, RepoOptions};

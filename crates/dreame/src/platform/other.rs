//! Systems without Unix file modes (Windows): the defaults stand.

use std::fs::OpenOptions;

/// Nothing to set: the system has no Unix file modes.
pub(crate) fn owner_only(_opts: &mut OpenOptions) {}

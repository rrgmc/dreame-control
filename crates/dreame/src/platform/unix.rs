//! Unix (Linux, macOS, Android): files can be made readable by their owner only.

use std::fs::OpenOptions;
use std::os::unix::fs::OpenOptionsExt;

/// Creates the file readable and writable by its owner only.
pub(crate) fn owner_only(opts: &mut OpenOptions) {
    opts.mode(0o600);
}

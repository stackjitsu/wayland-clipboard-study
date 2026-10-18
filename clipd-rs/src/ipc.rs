//! Trigger for compositor keybinding: `clipd select-next` / `clipd select N`.
//!
//! The daemon never grabs keyboard (no wl_seat). The compositor keybind
//! execs this binary; this module parses args and tells data_control/source
//! which slot to write back. TODO(r4): Unix socket for running instance
//! vs. exec-per-invocation; pick one and implement.

pub enum SelectCmd {
    Next,
    Index(usize),
}

/// TODO(r4): parse std::env::args into SelectCmd. Stub returns Next.
pub fn parse_args() -> SelectCmd {
    SelectCmd::Next
}

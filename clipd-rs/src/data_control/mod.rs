//! Manager/device + ring buffer. Mirrors wl-clip-persist data_control/mod.rs.
//!
//! TODO(r2): bind ext_data_control_manager_v1 via
//! `conn.bind_singleton_with_cb(..)` and store device handle here.
//! TODO(r3): SLOTS 1 -> N. TODO(r5): dedup + image/png.

pub mod offer;
pub mod source;

use std::collections::VecDeque;
use zeroize::Zeroizing;

pub const SLOTS: usize = 1;
pub const MAX_MIMES_PER_OFFER: usize = 4;

#[derive(Default)]
pub struct ClipboardState {
    /// Ring of stored clipboard texts, oldest evicted first.
    /// Passwords/credentials must be wiped on eviction (see `push`).
    pub slots: VecDeque<Zeroizing<String>>,
}

impl ClipboardState {
    /// Push text with dedup (skip if same as newest). Evict oldest with zeroize.
    /// TODO(r5): extend to image/png bytes (separate ring or enum payload).
    pub fn push(&mut self, text: String) {
        if self.slots.back().is_some_and(|last| last.as_str() == text) {
            return;
        }
        while self.slots.len() >= SLOTS {
            // Zeroizing<String> wipes on drop.
            self.slots.pop_front();
        }
        self.slots.push_back(Zeroizing::new(text));
    }
}

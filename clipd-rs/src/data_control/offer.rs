//! Offer side: mime list + receive(fd) read.
//!
//! TODO(r2): register offer event cb via `conn.set_callback_for(offer, ...)`.
//! Collect mime strings (<= MAX_MIMES_PER_OFFER, text/plain first).
//! TODO(r3): on selection event, call receive("text/plain") -> raw fd,
//! wrap in tokio::io::unix::AsyncFd to avoid blocking the runtime,
//! read fully, then ClipboardState::push().

/// Preferred read order: text/plain first, image/png later (r5).
pub const PREFERRED_MIMES: &[&str] = &["text/plain", "image/png"];

//! Source side: write-back via set_selection.
//!
//! TODO(r4): create ext_data_control_source_v1, offer mime types,
//! handle send(fd, mime) by writing slot bytes with write timeout,
//! then device.set_selection(source). Mirror wl-clip-persist source.rs.

//! `jitsi-protocol` — typed models and XML codecs for the Jitsi server wire
//! protocols.
//!
//! Current slice: Colibri2, the conference-control protocol of the Jitsi
//! Videobridge, plus the [`colibri2::MeetingTable`] that applies the
//! `create` and `expire` flags of a parsed `conference-modify`. See
//! [`colibri2`]. The fixtures this slice round-trips live in
//! `analysis/fixtures/colibri2/` at the repository root.

pub mod colibri2;

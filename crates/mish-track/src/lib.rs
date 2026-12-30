// SPDX-License-Identifier: GPL-3.0-only
//! Tracking: where a piece of a picture is in the next one.
//!
//! Only numbers here: whoever tracks gives the pictures and keeps what comes out. The camera
//! solver is not written yet; see docs/PARITY.md.
#![forbid(unsafe_code)]

mod camera;
mod net;
mod picture;
mod point;
mod region;
mod shape;
mod solve;

pub use camera::{CameraTracker, Stand};
pub use picture::Picture;
pub use point::{Area, Found, Lost, PointTracker};
pub use region::{Motion, RegionTracker, Warp};
pub use shape::ShapeTracker;

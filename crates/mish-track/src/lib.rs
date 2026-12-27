// SPDX-License-Identifier: GPL-3.0-only
//! Tracking: where a piece of a picture is in the next one.
//!
//! Only numbers here: whoever tracks gives the pictures and keeps what comes out. A stabilizer
//! without points and the camera solver are not written yet; see docs/PARITY.md.
#![forbid(unsafe_code)]

mod picture;
mod point;
mod region;
mod solve;

pub use picture::Picture;
pub use point::{Area, Found, Lost, PointTracker};
pub use region::{Motion, RegionTracker, Warp};

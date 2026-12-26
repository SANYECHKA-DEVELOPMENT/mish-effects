// SPDX-License-Identifier: GPL-3.0-only
//! Files that the system asks a program to open that may be running already.
//!
//! On Windows and Linux a double click starts the program with the path of the file. On macOS
//! it does not: Finder starts it without one, or finds it running, and sends it an Apple event.
//! Dropping a file on the icon in the Dock does the same. Those events are heard here.
//!
//! This is a crate of its own because it cannot do without `unsafe`: Objective-C calls into it.
#![deny(unsafe_code)]

#[cfg(target_os = "macos")]
mod mac;

use std::path::PathBuf;

/// From now on `heard` is given every file that the program is asked to open, on the main
/// thread. False if there is nothing to hear: on other systems, or not on that thread.
///
/// Call it once, before the event loop of the window begins: the file that the program was
/// started for comes before the window is there.
pub fn listen(heard: impl Fn(PathBuf) + 'static) -> bool {
    #[cfg(target_os = "macos")]
    return mac::listen(Box::new(heard));
    #[cfg(not(target_os = "macos"))]
    {
        drop(heard);
        false
    }
}

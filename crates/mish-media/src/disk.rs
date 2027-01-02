// SPDX-License-Identifier: GPL-3.0-only
//! How much room there is where a movie will be written.

use std::path::Path;

/// Bytes that may still be written in the folder `dir`, or in the nearest one above it that is
/// there. `None` if the system does not say.
pub fn room(dir: &Path) -> Option<u64> {
    let dir = std::path::absolute(dir).ok()?;
    let there = dir.ancestors().find(|d| d.is_dir())?;
    free(there)
}

#[cfg(unix)]
fn free(dir: &Path) -> Option<u64> {
    let s = rustix::fs::statvfs(dir).ok()?;
    Some(s.f_bavail.saturating_mul(s.f_frsize))
}

#[cfg(windows)]
#[allow(unsafe_code)]
fn free(dir: &Path) -> Option<u64> {
    use std::os::windows::ffi::OsStrExt;
    use std::ptr::null_mut;
    use windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
    let name: Vec<u16> = dir.as_os_str().encode_wide().chain([0]).collect();
    let mut left = 0u64;
    // SAFETY: the name ends with a zero and lives through the call, as does the number that is
    // written; the other two may be null.
    let ok = unsafe { GetDiskFreeSpaceExW(name.as_ptr(), &mut left, null_mut(), null_mut()) };
    (ok != 0).then_some(left)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_disk_has_room_also_for_a_folder_that_is_not_there_yet() {
        let tmp = std::env::temp_dir();
        let here = room(&tmp).expect("the system says");
        assert!(here > 0);
        let later = room(&tmp.join("mish-none").join("inside")).expect("the same disk");
        // Others write to it meanwhile.
        assert!(later.abs_diff(here) < 4 << 30, "{here} {later}");
    }
}

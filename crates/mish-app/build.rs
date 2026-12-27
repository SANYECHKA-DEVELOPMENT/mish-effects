// SPDX-License-Identifier: GPL-3.0-only
//! Gives the Windows program its icon, that of its project files and the details Explorer shows
//! about it.

fn main() {
    println!("cargo::rerun-if-changed=../../assets/brand/icon.ico");
    println!("cargo::rerun-if-changed=../../assets/brand/project.ico");
    #[cfg(windows)]
    {
        let mut r = winresource::WindowsResource::new();
        r.set_icon("../../assets/brand/icon.ico")
            // The installer names it by this number.
            .set_icon_with_id("../../assets/brand/project.ico", "2")
            .set("ProductName", "MISH Effects")
            .set("CompanyName", "SANYECHKA DEVELOPMENT")
            .set("FileDescription", "MISH Effects")
            .set("LegalCopyright", "SANYECHKA DEVELOPMENT, GPL-3.0-only");
        if let Err(e) = r.compile() {
            // Without the Windows SDK the program works, only without its icon.
            println!("cargo::warning=no icon in the program: {e}");
        }
    }
}

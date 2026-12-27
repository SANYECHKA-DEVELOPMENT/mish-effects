// SPDX-License-Identifier: GPL-3.0-only
//! `cargo xtask icons`: render the brand SVGs into icons for every system (assets/brand/BRAND.md).
//!
//! Each system gets icons drawn to its own grid, so the app sits right next to other apps:
//! - macOS (`icon.icns`, `png/macos-*.png`): squircle body of 824 in a 1024 canvas, with a
//!   shadow. A full-bleed icon would look larger than every other app in the Dock.
//! - Windows (`icon.ico`): rounded tile, sizes for 100-250 % display scaling.
//! - Linux (`linux/hicolor`): freedesktop icon theme layout, with a symbolic icon for GNOME.
//!
//! Project files have an icon of their own (`project.icns`, `project.ico`, `mimetypes` in
//! `linux/hicolor`): a sheet, which every system shows without a tile under it.
//!
//! Sizes up to 48 use a simplified drawing: below 64 px the tangent handles of the full mark
//! are thinner than a pixel and turn into noise.

use crate::Result;
use std::fs;
use std::path::Path;

const PNG_SIZES: &[u32] = &[16, 24, 32, 48, 64, 128, 256, 512, 1024];
/// 20, 40 and 96 are what the Windows taskbar and Explorer ask for at 125-250 % scaling.
const ICO_SIZES: &[u32] = &[16, 20, 24, 32, 40, 48, 64, 96, 128, 256];
const ICNS_SIZES: &[u32] = &[16, 32, 64, 128, 256, 512, 1024];
const MACOS_PNG_SIZES: &[u32] = &[256, 512];
const LINUX_SIZES: &[u32] = &[16, 22, 24, 32, 48, 64, 128, 256, 512];
/// Icon name in the Linux icon theme and in the `.desktop` file.
pub const LINUX_ICON_NAME: &str = "mish-effects";
/// The icon of project files there: their type with a dash.
pub const LINUX_PROJECT_ICON: &str = "application-x-mish-project";

struct Pair {
    big: resvg::usvg::Tree,
    small: resvg::usvg::Tree,
}

impl Pair {
    fn load(brand: &Path, big: &str, small: &str) -> Result<Pair> {
        Ok(Pair {
            big: load(&brand.join(big))?,
            small: load(&brand.join(small))?,
        })
    }

    fn render(&self, size: u32) -> Result<Vec<u8>> {
        render(if size <= 48 { &self.small } else { &self.big }, size, size)
    }
}

fn io(e: impl std::fmt::Display) -> String {
    e.to_string()
}

pub fn generate(root: &Path) -> Result {
    let brand = root.join("assets/brand");
    let generic = Pair::load(&brand, "icon.svg", "icon-small.svg")?;
    let macos = Pair::load(&brand, "icon-macos.svg", "icon-macos-small.svg")?;
    let linux = Pair::load(&brand, "icon-linux.svg", "icon-linux-small.svg")?;
    let project = Pair::load(&brand, "project.svg", "project-small.svg")?;

    let png_dir = brand.join("png");
    fs::create_dir_all(&png_dir).map_err(io)?;
    for &s in PNG_SIZES {
        save_png(
            &png_dir.join(format!("icon-{s}.png")),
            &generic.render(s)?,
            s,
            s,
        )?;
    }
    for &s in MACOS_PNG_SIZES {
        save_png(
            &png_dir.join(format!("macos-{s}.png")),
            &macos.render(s)?,
            s,
            s,
        )?;
    }

    for (pair, name) in [(&generic, "icon.ico"), (&project, "project.ico")] {
        save_ico(&brand.join(name), pair)?;
    }
    for (pair, name) in [(&macos, "icon.icns"), (&project, "project.icns")] {
        save_icns(&brand.join(name), pair)?;
    }

    let hicolor = brand.join("linux/hicolor");
    for (pair, sub, name) in [
        (&linux, "apps", LINUX_ICON_NAME),
        (&project, "mimetypes", LINUX_PROJECT_ICON),
    ] {
        for &s in LINUX_SIZES {
            let dir = hicolor.join(format!("{s}x{s}/{sub}"));
            fs::create_dir_all(&dir).map_err(io)?;
            save_png(&dir.join(format!("{name}.png")), &pair.render(s)?, s, s)?;
        }
    }
    for (src, sub, name) in [
        (
            "icon-linux.svg",
            "scalable/apps",
            format!("{LINUX_ICON_NAME}.svg"),
        ),
        (
            "icon-symbolic.svg",
            "symbolic/apps",
            format!("{LINUX_ICON_NAME}-symbolic.svg"),
        ),
        (
            "project.svg",
            "scalable/mimetypes",
            format!("{LINUX_PROJECT_ICON}.svg"),
        ),
    ] {
        let dir = hicolor.join(sub);
        fs::create_dir_all(&dir).map_err(io)?;
        fs::copy(brand.join(src), dir.join(name)).map_err(io)?;
    }

    let social = brand.join("social-preview.svg");
    if social.exists() {
        let tree = load(&social)?;
        save_png(
            &brand.join("social-preview.png"),
            &render(&tree, 1280, 640)?,
            1280,
            640,
        )?;
    }

    println!(
        "icons: {} PNGs, .ico ({} sizes) and .icns ({} sizes) of the program and its projects, linux/hicolor ({} sizes + svg + symbolic) -> {}",
        PNG_SIZES.len() + MACOS_PNG_SIZES.len(),
        ICO_SIZES.len(),
        ICNS_SIZES.len(),
        LINUX_SIZES.len(),
        brand.display()
    );
    Ok(())
}

fn save_ico(path: &Path, pair: &Pair) -> Result {
    let mut ico = ico::IconDir::new(ico::ResourceType::Icon);
    for &s in ICO_SIZES {
        let img = ico::IconImage::from_rgba_data(s, s, pair.render(s)?);
        ico.add_entry(ico::IconDirEntry::encode(&img).map_err(io)?);
    }
    ico.write(fs::File::create(path).map_err(io)?).map_err(io)
}

fn save_icns(path: &Path, pair: &Pair) -> Result {
    let mut icns = icns::IconFamily::new();
    for &s in ICNS_SIZES {
        let img =
            icns::Image::from_data(icns::PixelFormat::RGBA, s, s, pair.render(s)?).map_err(io)?;
        icns.add_icon(&img)
            .map_err(|e| format!("icns {s}px: {e}"))?;
    }
    icns.write(fs::File::create(path).map_err(io)?).map_err(io)
}

fn load(path: &Path) -> Result<resvg::usvg::Tree> {
    let data = fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    resvg::usvg::Tree::from_data(
        &data,
        &resvg::usvg::Options::default(),
        &resvg::usvg::Resolvers::default(),
    )
    .map_err(|e| format!("{}: {e}", path.display()))
}

/// Render to straight (non-premultiplied) RGBA8.
pub fn render(tree: &resvg::usvg::Tree, w: u32, h: u32) -> Result<Vec<u8>> {
    let mut pixmap = resvg::tiny_skia::Pixmap::new(w, h).ok_or("bad pixmap size")?;
    let size = tree.size();
    let t =
        resvg::tiny_skia::Transform::from_scale(w as f32 / size.width(), h as f32 / size.height());
    resvg::render(tree, t, &mut pixmap.as_mut());
    Ok(pixmap
        .pixels()
        .iter()
        .flat_map(|p| {
            let c = p.demultiply();
            [c.red(), c.green(), c.blue(), c.alpha()]
        })
        .collect())
}

fn save_png(path: &Path, rgba: &[u8], w: u32, h: u32) -> Result {
    image::save_buffer(path, rgba, w, h, image::ColorType::Rgba8)
        .map_err(|e| format!("{}: {e}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What each system is told about project files names an icon that is there, whole.
    #[test]
    fn project_files_have_their_icon_on_every_system() {
        let root = crate::root();
        let brand = root.join("assets/brand");
        let read = |p: &str| fs::read_to_string(root.join(p)).expect(p);

        let ico = fs::File::open(brand.join("project.ico")).expect("project.ico");
        let ico = ico::IconDir::read(ico).expect("project.ico");
        let sizes: Vec<u32> = ico.entries().iter().map(|e| e.width()).collect();
        assert_eq!(sizes, ICO_SIZES);
        // The second icon of the program, as its resource.
        assert!(read("crates/mish-app/build.rs").contains(r#"brand/project.ico", "2")"#));
        let setup = read("packaging/windows/mish-effects.iss");
        assert!(
            setup.contains(r#"DefaultIcon"; ValueType: string; ValueData: "{app}\mish.exe,-2""#)
        );

        let icns = fs::File::open(brand.join("project.icns")).expect("project.icns");
        let icns = icns::IconFamily::read(icns).expect("project.icns");
        assert_eq!(icns.available_icons().len(), ICNS_SIZES.len());
        let plist = read("packaging/macos/Info.plist");
        assert!(plist.contains("<key>UTTypeIconFile</key>\n\t\t\t<string>project</string>"));
        // The type that has the icon is also the one that the program opens.
        let kind = "<string>io.github.sanyechka-development.mish-effects.project</string>";
        assert_eq!(plist.matches(kind).count(), 2);

        let named = format!("<icon name=\"{LINUX_PROJECT_ICON}\"/>");
        assert!(read("packaging/linux/mish-effects.xml").contains(&named));
        for s in LINUX_SIZES {
            let file = format!("linux/hicolor/{s}x{s}/mimetypes/{LINUX_PROJECT_ICON}.png");
            let size = image::image_dimensions(brand.join(&file)).expect(&file);
            assert_eq!(size, (*s, *s), "{file}");
        }
    }
}

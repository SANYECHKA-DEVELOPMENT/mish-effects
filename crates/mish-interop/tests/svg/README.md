# SVG files for tests

`crates/mish-interop` reads each of them, and `crates/mish-cli/tests/svg.rs` compares the
picture the program makes of it with the one that Chrome made and the one that resvg makes.

| Files | Written by |
|---|---|
| `shapes.svg`, `gradients.svg`, `groups.svg`, `clips.svg`, `opacity.svg`, `corners.svg` | hand, for this folder |
| `cairo/*.svg` | rsvg-convert 2.63.5 with cairo 1.18.6: `rsvg-convert -f svg shapes.svg -o cairo/shapes.svg` |
| `poppler/*.svg` | rsvg-convert to PDF, then pdftocairo 26.12.0: `rsvg-convert -f pdf shapes.svg -o shapes.pdf`, `pdftocairo -svg shapes.pdf poppler/shapes.svg` |

`chrome/*.png` are the same files in Chrome 159.0.8154.113 on macOS, each as an `<img>` of 320
by 240 on a white page without margins: `--headless=new --window-size=320,240
--force-device-scale-factor=1 --screenshot=...`. A new test file needs a picture there too.

The test also takes `assets/brand/*.svg`, which `tools/brand/brand.py` writes.

`cairo/opacity.svg` is not compared as a picture. cairo writes the transparency of a group as a
mask and blending as a filter, and neither comes over; the test checks that the list of what
was left out says so. It was made from `opacity.svg` when that still had a transparent group
inside another one.

Files exported by the programs people draw in (Inkscape, Illustrator, Figma, Affinity) are
not here yet: none of them is on the machines these were made on. A file that comes in wrong
is welcome in an issue.

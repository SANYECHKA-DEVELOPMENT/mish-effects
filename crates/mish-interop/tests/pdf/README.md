# PDF files for tests

`crates/mish-cli/tests/pdf.rs` compares the picture the program makes of each of them with the
one in `viewer`, and `crates/mish-interop/src/pdf/tests.rs` reads each of them damaged.

| Files | Written by |
|---|---|
| `hand/*.pdf` | `node hand/make.mjs hand`, for this folder |
| `skia/*.pdf` | Chrome 159 on Windows 11, `--headless=new --print-to-pdf`, from the files of the same names in `tests/svg`, each on a page of its own size; `text` with the IBM Plex of `assets/fonts` |
| `windows/printed.pdf` | Microsoft Print to PDF, by `windows/print.ps1`; the name of the user is taken out |

`viewer/*.png` are what the PDF viewer built into Windows 11 (`Windows.Data.Pdf`) draws, by
`viewer/render.ps1`: eight times as large as the page, then made smaller with
`ffmpeg -vf scale=iw/8:ih/8:flags=area`, as its own edges are darker than they should be.

Two of them are not from that viewer, as it draws them wrong: it takes no notice of masks that
are turned round (`skia-masks`) and of groups that blend by themselves (`skia-corners`). They are
the SVG files that those pages were printed from, drawn by Chrome with
`--force-device-scale-factor=6` and made smaller in the same way.

What that viewer does not know at all, such as colours by a formula, is tested by numbers in
`src/pdf/tests.rs`.

No file from Illustrator is here yet: it is not on the machine these were made on. One that
comes in wrong is welcome in an issue.

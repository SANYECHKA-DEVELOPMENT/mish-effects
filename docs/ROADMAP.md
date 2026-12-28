# Roadmap

The work is ordered by releases. Each release is a program someone can use for a kind of work they could not do with the one before, and it closes when every line of its "Done when" is proven by a test, a reference image, a measurement or a screenshot. Feature status is in [PARITY.md](PARITY.md); the feature target is After Effects 27.0.

Cut anew on 28 December 2026, after 0.1.0: it held most of what 0.2 to 0.5 were to bring, so the numbers begin again after it. Tasks are in [Issues](https://github.com/SANYECHKA-DEVELOPMENT/mish-effects/issues), each release is a [milestone](https://github.com/SANYECHKA-DEVELOPMENT/mish-effects/milestones) there, and that is where to see how far it is. Every row of the parity table that is not done belongs to a task of one release.

## Rules

1. **A feature is done when it is in the window.** Model, rendering, control, undo, both languages, the keyboard, a test. An engine feature without a control counts as partial in the parity table.
2. **Every release has a scenario** that an automated test plays through the interface, from an empty project to a finished file.
3. **Safety of work comes first.** A fault that can lose or damage a project stops everything else.
4. **Debts have a release.** What a decision record puts off is listed below with the release that pays for it.
5. **Nothing waits for the whole.** Parallel tracks touch different crates; what they share is listed in the release.

## Where we are

**0.1.0, December 2026, is the first release.** It has layers and keyframes, shapes and masks, text with animators, expressions, more than fifty effects, keying, the point tracker, stabilisation and masks that follow, a cache and rendering ahead, sound and export. Which of it is whole and which in part is in [PARITY.md](PARITY.md).

Still open: nothing has been compared with After Effects, and nobody has installed it on a clean Windows 10.

## Releases

| Release | For whom it is enough | Contents |
|---|---|---|
| **0.1.0** | someone who cuts, titles, animates and keys a short film | the first release |
| **0.1.x** | those who have it | what people report |
| **0.2 Compositing** | cleaning up shots | warps on a mesh, paint, clone and eraser, rotoscoping, time effects, grain |
| **0.3 Moving in, handing over** | people who come from After Effects, and studios | project migration, SVG, PSD, Lottie, every output format, HDR, render in the background |
| **0.4 Space** | 3D titles and product shots | classic and advanced 3D, per-character 3D |
| **0.5 Rich** | effects-heavy work | simulation, stylising, layer styles, sound effects, puppet, planar and camera tracking, object selection |
| **0.6 Open** | plugin authors, pipelines | OpenFX host, WGSL and WASM plugins, scripting, automation server |
| **1.0** | everyone | accuracy, speed, robustness, signed installers, documentation |

### 0.2 Compositing

What is left of it after 0.1.0: Bezier and mesh warps and a brush that pushes the picture; brush, clone and eraser with strokes that have keyframes; rotoscoping; echo, posterize time and other effects that read another moment; optical flow; grain, taken away, added and matched; Cryptomatte; sound as a picture; rolling shutter. Also what an everyday grade and clean-up still miss: the rest of the colour effects and one for a whole grade with a histogram, blurs, distortions, generated pictures and transitions, masks from letters, and the time each effect takes.

Done when: every effect has a reference image, a NaN test and a 4K timing; a green-screen shot goes from footage to a finished composite in the scenario.

### 0.3 Moving in, handing over

After Effects projects through an export script that runs there, then `.aep` and `.aepx` directly; an honest report of what came over; SVG as shapes, PSD with layers, AI, Lottie both ways, OTIO or FCPXML. Output templates and several outputs per job, pause and resume, HEVC 10-bit, AV1, VP9 with alpha, every ProRes, DNxHR, GIF, APNG, WebP, multilayer EXR, HDR10 and HLG; rendering in a separate process and on several machines; several sound tracks. Also what those who come from there look for: assistants for keyframes, the rest of the graph editor, a chart of compositions, panels in windows of their own, proxies made by the program, ready animations of text, data for expressions.

Done when: 20 projects migrate with a report that matches; every output passes `ffprobe` and opens in two players; a killed render goes on; no damaged import crashes the program.

### 0.4 Space

3D layers, cameras, lights, shadows, depth of field; glTF and OBJ with animation, PBR, HDRI, extrusion, primitives; handles and several views; depth, normal and ID passes; per-character 3D.

Done when: scenes match on three GPU backends; the Khronos glTF samples render correctly; 3D, 2D and adjustment layers interleave as they should.

### 0.5 Rich

Waves D (particles, rain, snow, water, shatter), E (cartoon, glitch, halftone, pixel sorting and others) and F (nine layer styles, VR, sound effects); puppet; planar, face and camera tracking; object selection with a local model; content-aware fill.

Done when: the conditions of 0.2 for each effect; frame 500 of a simulation is the same reached by playing and by jumping; the camera solver restores a known path within tolerance.

### 0.6 Open

OpenFX host in its own process, WGSL and WASM plugins with limits and permissions, a template and three examples; project scripts, console, own panels, essential graphics; automation server, off by default and local only.

Done when: a plugin that crashes, hangs and eats memory does not disturb work; three open OFX plugins render correctly on three systems.

### 1.0

Every parity row with evidence; comparison with After Effects on ten scenes; 24 hours of fuzzing for every parser and the messages between processes; 8 hours of random work; an independent audit; signed and notarised installers (also ARM64, AppImage, Flatpak), verified update with rollback, documentation site, demo projects.

Done when: no open crashes; all budgets met; a clean machine of each system installs, opens a demo, renders and uninstalls without leftovers.

## Debts and the release that pays them

| Debt | From | Release |
|---|---|---|
| Saving on the interface's thread | review | check before 0.2 |
| Playback opens device and files on every loop | review | check before 0.2 |
| Plan of a composition used many times grows without limit | review | check before 0.2 |
| Mip levels of odd and one-pixel sides | review | check before 0.2 |
| Images larger than the GPU's texture limit | [ADR 008](adr/008-render-graph-blending-color.md) | check before 0.2 |
| Adaptive motion blur samples, nested compositions under motion blur | ADR 008 | check before 0.2 |
| Export writes over the old file from the first frame | review | check before 0.2 |
| Only one of several sound tracks | ADR 009 | 0.3 |
| VAAPI encoding, VP9 alpha | ADR 009 | 0.3 |
| Hardware decoding on D3D11VA, VAAPI and CUDA never tried by hand | ADR 009 | check before 0.2 |
| Nothing compared with After Effects yet: 0 rows | [FIDELITY.md](FIDELITY.md) | as soon as someone with After Effects runs the script |
| Source files over 800 lines (timeline, engine, window) | review | check before 0.2 |

## Tracks, and where help is wanted

| Track | Crates |
|---|---|
| **Engine**: cache, effects framework, expressions, plugins | `mish-render`, `mish-effects`, `mish-expr`, `mish-plugin` |
| **Content**: timeline, shapes, masks, text, 3D | `mish-vector`, `mish-text`, `mish-scene3d`, timeline and viewer tools in `mish-app` |
| **Formats and delivery**: sandbox, codecs, import and export, packages, fuzzing | `mish-media`, `mish-media-helper`, `mish-export`, `mish-interop`, `xtask` |

The third track has nobody to itself yet. It touches little of what the others change, so it is the place to join: see [CONTRIBUTING.md](../CONTRIBUTING.md). A Linux machine and access to After Effects would help the most, as the project lacks both.

Out of scope: Adobe cloud services (generative features, Stock, Libraries, Team Projects) and binary After Effects plugins (`.aex`, `.plugin`), which use a separate SDK license and a foreign ABI.

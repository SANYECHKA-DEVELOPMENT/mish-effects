# Roadmap

The work is ordered by releases. Each release is a program someone can use for a kind of work they could not do with the one before, and it closes when every line of its "Done when" is proven by a test, a reference image, a measurement or a screenshot. Feature status is in [PARITY.md](PARITY.md); the feature target is After Effects 27.0.

Cut anew on 28 December 2026, after 0.1.0: it held most of what 0.2 to 0.5 were to bring, so the numbers begin again after it. Tasks are in [Issues](https://github.com/SANYECHKA-DEVELOPMENT/mish-effects/issues), each release is a [milestone](https://github.com/SANYECHKA-DEVELOPMENT/mish-effects/milestones) there, and that is where to see how far it is. Every row of the parity table that is not done belongs to a task of one release.

## Rules

1. **A feature is done when it is in the window.** Model, rendering, control, undo, both languages, the keyboard, a test. An engine feature without a control counts as partial in the parity table.
2. **Every line of releases has a scenario** that an automated test plays through the interface, from an empty project to a finished file. It is played by the time the last release of the line is out.
3. **Safety of work comes first.** A fault that can lose or damage a project stops everything else.
4. **Debts have a release.** What a decision record puts off is listed below with the release that pays for it.
5. **Nothing waits for the whole.** Parallel tracks touch different crates; what they share is listed in the release.

## Where we are

**0.2.1, January 2027, is the third release**, and the first that the one before it offers and installs by itself. It adds SVG files as shapes that can be changed, eleven more effects on colours and four more transitions. Which of it is whole and which in part is in [PARITY.md](PARITY.md).

0.2.0, January 2027, was the second, and the last one that had to be fetched by hand. To what 0.1.0 had it added masks that change their shape with what they are around, objects of a render chosen by a click, keys with an edge of their own, new frames from motion, grain, the rolling shutter, sound as a picture, grading with a histogram, effects that draw, masks from letters and many more formats to render to.

0.1.0, December 2026, was the first: layers and keyframes, shapes and masks, text with animators, expressions, more than fifty effects, keying, the point tracker, stabilisation and masks that follow, a cache and rendering ahead, sound and export.

Still open: nothing has been compared with After Effects, and nobody has installed it on a clean Windows 10.

## Releases

| Release | For whom it is enough | Contents |
|---|---|---|
| **0.1.0** | someone who cuts, titles, animates and keys a short film | the first release |
| **Anytime** | whoever can help | trials on other machines and in After Effects, translations read by those who speak the language: it does not hold a release |
| **0.2 Compositing** | cleaning up shots | warps on a mesh, paint, clone and eraser, rotoscoping, time effects, grain, SVG as shapes |
| **0.3 Moving in, handing over** | people who come from After Effects, and studios | project migration, PSD, Lottie, every output format, HDR, render in the background |
| **0.4 Space** | 3D titles and product shots | classic and advanced 3D, per-character 3D |
| **0.5 Rich** | effects-heavy work | simulation, stylising, layer styles, sound effects, puppet, planar and camera tracking, object selection |
| **0.6 Open** | plugin authors, pipelines | OpenFX host, WGSL and WASM plugins, scripting, automation server |
| **1.0** | everyone | accuracy, speed, robustness, signed installers, documentation |

### One release after another

Since 30 December 2026 no line waits until all of it is done. Each is cut into releases, a release is a milestone, and it is out as soon as its tasks are closed. What is reported about a release that is out goes into the next one.

| Release | What it brings |
|---|---|
| **0.2.0** | what came since 0.1.0: effects of time, new frames from motion, grain, rolling shutter, sound as a picture; rotoscoping, mattes and Cryptomatte, very large pictures; blurs, distortions, generated pictures, grading with a histogram, the time each effect takes; masks from letters and curves by their points alone; every output format and several sound tracks; themes with letters and pictures; updates that the program downloads and installs by itself |
| **0.2.1** | the colour effects and the transitions that were missing, and SVG files as shapes |
| **0.2.2** | paint, clone and eraser, a brush that pushes the picture, warps on a mesh |
| **0.3.0** | moving in: projects from After Effects by a script, PSD, Lottie, AI and PDF, and what the program finds out about footage by itself |
| **0.3.1** | handing over: a render queue for real work, rendering in a process of its own, HDR, the frame on a second screen, colour management, proxies, a project put in order |
| **0.3.2** | at home: keyframe assistants, the rest of the graph editor, a chart of compositions, panels in windows of their own, text and expressions, `.aep` read directly, a cut from an editing program, and the scenario of the line |
| **0.4.0** | space: layers, cameras, lights and shadows, handles and several views |
| **0.4.1** | models, materials, text and shapes with depth, letters in space, depth and normals as pictures, and the scenario of the line |
| **0.5.0** | looks, nine layer styles, effects for sound, pictures all around |
| **0.5.1** | particles, rain and snow, a picture that breaks, puppet |
| **0.5.2** | trackers for flat things, faces and the camera, an object chosen with a click, a hole that is filled, and the scenario of the line |
| **0.6.0** | plugins: OpenFX, effects of one's own, WebAssembly, a guide for their authors |
| **0.6.1** | scripts and a console, panels of one's own, templates, a server for automation, and the scenario of the line |
| **0.9.0** | proof: every row of the parity table, ten scenes against After Effects, made-up files for everything that reads, hours of random work |
| **1.0** | an audit from outside, signed installers, the documentation, demo projects, and the program for everybody |

### 0.2 Compositing

What is left of it after 0.1.0: Bezier and mesh warps and a brush that pushes the picture; brush, clone and eraser with strokes that have keyframes; rotoscoping; echo, posterize time and other effects that read another moment; optical flow; grain, taken away, added and matched; sound as a picture; rolling shutter. Also what an everyday grade and clean-up still miss: the rest of the colour effects and one for a whole grade with a histogram, blurs, distortions, generated pictures and transitions, masks from letters, and the time each effect takes. SVG files come in as shapes in 0.2.1, ahead of the rest of moving in, because shapes from a vector layer wait for it.

Done when: every effect has a reference image, a NaN test and a 4K timing; a green-screen shot goes from footage to a finished composite in the scenario.

### 0.3 Moving in, handing over

After Effects projects through an export script that runs there, then `.aep` and `.aepx` directly; an honest report of what came over; PSD with layers, AI, Lottie both ways, OTIO or FCPXML. Output templates and several outputs per job, pause and resume, HEVC 10-bit, AV1, VP9 with alpha, every ProRes, DNxHR, GIF, APNG, WebP, multilayer EXR, HDR10 and HLG; rendering in a separate process and on several machines; several sound tracks. Also what those who come from there look for: assistants for keyframes, the rest of the graph editor, a chart of compositions, panels in windows of their own, proxies made by the program, data for expressions.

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

Looked through on 1 January 2027. What is struck out is paid, and the last column says what proves it.

| Debt | From | Release, or proof |
|---|---|---|
| ~~Saving on the interface's thread~~ | review | paid: the thread of the journal saves, `mish-app` session.rs changes_made_during_a_save_stay_unsaved_and_survive |
| ~~Playback opens device and files on every loop~~ | review | paid: `mish-app` playback.rs a_loop_with_sound_keeps_its_device |
| ~~Plan of a composition used many times grows without limit~~ | review | paid: planned and drawn once, and refused above 100 000 layers, `mish-render` tests/compositing.rs |
| ~~Mip levels of odd and one-pixel sides~~ | review | paid: `mish-render` tests/mips.rs |
| ~~Images larger than the GPU's texture limit~~ | [ADR 008](adr/008-render-graph-blending-color.md) | paid: [ADR 021](adr/021-large-pictures.md), `mish-render` tests/large.rs |
| ~~Adaptive motion blur samples, nested compositions under motion blur~~ | ADR 008 | paid: [ADR 025](adr/025-light-effects-and-motion-blur.md); one larger than a texture is [#17](https://github.com/SANYECHKA-DEVELOPMENT/mish-effects/issues/17) |
| ~~Export writes over the old file from the first frame~~ | review | paid: `mish-export` part.rs a_file_is_replaced_only_by_a_whole_one |
| ~~Only one of several sound tracks~~ | ADR 009 | paid: `mish-media-helper` tests/audio.rs sound_tracks_are_listed_and_heard_together, chosen in the settings of the footage |
| ~~VAAPI encoding, VP9 alpha~~ | ADR 009 | paid: [ADR 056](adr/056-output-formats.md), VP9 in `mish-media-helper` tests/formats.rs a_chart_survives_every_format; VAAPI still waits for a card, see below |
| ~~Hardware decoding on D3D11VA and CUDA never tried by hand~~ | ADR 009 | paid: the same pixels as in software on an RTX 4080, `mish-media-helper` tests/robust.rs |
| Hardware decoding and encoding on VAAPI never tried by hand | ADR 009 | as soon as someone has such a card, [#23](https://github.com/SANYECHKA-DEVELOPMENT/mish-effects/issues/23) |
| Nothing compared with After Effects yet: 0 rows | [FIDELITY.md](FIDELITY.md) | as soon as someone with After Effects runs the script, [#26](https://github.com/SANYECHKA-DEVELOPMENT/mish-effects/issues/26) |
| Source files over 800 lines | review | does not hold a release, [#160](https://github.com/SANYECHKA-DEVELOPMENT/mish-effects/issues/160) |

## Tracks, and where help is wanted

| Track | Crates |
|---|---|
| **Engine**: cache, effects framework, expressions, plugins | `mish-render`, `mish-effects`, `mish-expr`, `mish-plugin` |
| **Content**: timeline, shapes, masks, text, 3D | `mish-vector`, `mish-text`, `mish-scene3d`, timeline and viewer tools in `mish-app` |
| **Formats and delivery**: sandbox, codecs, import and export, packages, fuzzing | `mish-media`, `mish-media-helper`, `mish-export`, `mish-interop`, `xtask` |

The third track has nobody to itself yet. It touches little of what the others change, so it is the place to join: see [CONTRIBUTING.md](../CONTRIBUTING.md). A Linux machine and access to After Effects would help the most, as the project lacks both.

Out of scope: Adobe cloud services (generative features, Stock, Libraries, Team Projects) and binary After Effects plugins (`.aex`, `.plugin`), which use a separate SDK license and a foreign ABI.

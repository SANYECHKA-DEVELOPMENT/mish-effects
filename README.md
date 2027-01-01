<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/brand/wordmark-dark.svg">
    <img alt="MISH Effects" src="assets/brand/wordmark-light.svg" width="420">
  </picture>
</p>

<p align="center"><em>Motion graphics and compositing. GPU-first, written in Rust.</em><br>by <strong>SANYECHKA DEVELOPMENT</strong></p>

<p align="center"><strong><a href="#download">Download 0.2.1</a></strong> · <a href="README.ru.md">По-русски</a></p>

<p align="center">
  <a href="https://github.com/SANYECHKA-DEVELOPMENT/mish-effects/actions/workflows/ci.yml?query=branch%3Amain"><img alt="CI" src="https://github.com/SANYECHKA-DEVELOPMENT/mish-effects/actions/workflows/ci.yml/badge.svg?branch=main"></a>
  <a href="LICENSE"><img alt="License: GPL-3.0-only" src="https://img.shields.io/badge/license-GPL--3.0--only-0E2A2B"></a>
  <img alt="Platforms" src="https://img.shields.io/badge/platforms-macOS%20%7C%20Linux%20%7C%20Windows-0E2A2B">
  <img alt="Status" src="https://img.shields.io/badge/status-alpha-E6FF5C">
</p>

> **Status: alpha.** You can import footage, cut and stack it, draw shapes and masks and animate their paths, open an SVG file as shapes you can change, blend and matte layers, put effects on them, grade a shot with its histogram in view, take a green screen away, make a layer follow a point in a film and a mask follow whoever walks through it, slow a film down with frames nobody shot, animate all of it with keyframes, curves and expressions, letters one by one too, play the result with sound and export a movie. 3D and plugins are still to come. Version 0.2.1 is out and is the one to [download](#download); what it and 0.2.0 before it brought is [listed below](#new). The [roadmap](docs/ROADMAP.md) says what comes when, the [parity table](docs/PARITY.md) what exists today.

![The MISH Effects window: a title with its motion path in the viewer, its keyframes in the timeline](docs/screenshots/window.png)

## What it is

MISH Effects is an open-source desktop application for motion graphics and compositing: layers, keyframes, masks, text, expressions, effects and tracking, on macOS, Linux and Windows.

It is for motion designers and compositors who want a tool that runs the same on all three systems. Scripts, plugins and 3D are planned.

It is free and stays free: open source under the GPL, no account, no telemetry. It asks the internet for two things only: whether there is a new version, if you let it, and that version itself, when you tell it to. Whether you have paid is not among them: there is nothing to pay.

It aims to differ in five ways: the preview stays on the GPU end to end, video is decoded and encoded in hardware, render accuracy is measured against reference frames rather than claimed, media is read in a separate sandboxed process so a bad file cannot take the project down, and OpenFX plugins, when they come, will run apart in the same way.

## What works today

<a id="new"></a>

### New in 0.2.1

0.2.0 said it would get the next version itself. This is the next version, so it can show that it meant it. There are three new things in it.

- **SVG files, as shapes.** An SVG file comes in as a composition of the size of the drawing, with shape layers in it: paths, fills, strokes, gradients, groups, clips, transparency and blending modes, all of them yours to change and to animate. What shapes cannot hold, such as text, pictures, masks and filters, is named in a list after the import, so nothing goes missing behind your back.
- **Eleven more effects on colours.** Brightness & Contrast, Channel Mixer, Vibrance, Black & White with a weight for each colour and a tint, Gamma, Pedestal and Gain, Selective Colour, Equalize, and Colour Cycle, which lays a circle of up to six colours over the tones. Change Colour, Replace Colour and Leave One Colour choose a colour by its hue, so that its shadows and lights come along. They are side by side in [`examples/shades.mish`](examples/shades.mish).
- **Four more transitions.** Iris, a hole with three to a hundred points that may be a star; Blinds; Block Dissolve; and Turning Cards, which can have another layer on their back. See [`examples/transitions.mish`](examples/transitions.mish).

### New in 0.2.0

Version 0.1.0 did not get to be the newest one for long. All of this came after it, and 0.2.0 has it.

- **The last update you fetch yourself.** All that 0.1.0 could do about a newer version was tell you. In 0.2.0 the same window has “Download and install”: the program gets the package, keeps it only if we signed for it, and puts it in place when it closes, or at once with “Restart now”. Nothing is installed without asking. With a `.deb` or an `.rpm` it hands you the checked package and leaves the rest to your system: we are not going to ask for your password. `mish --update` does the same without a window, for scripts and for machines nobody sits at, and `mish --version` says which version a copy is.
- **A grade in one effect.** White balance, tones, curves, colour wheels and a vignette are one effect now, Grade, in sections that open and close, with a histogram of the result. Levels, Curves and the keys by brightness and by a range of colours have a histogram above them too, so nobody has to set them blind any more. Auto Tones finds black, white and a colour cast by itself, and Shadows/Highlights opens dark and bright places without a halo at their edges. [`examples/grading.mish`](examples/grading.mish) has them side by side.
- **Masks that keep up.** Draw around somebody on one frame, and the mask changes its shape with them on the others: rotoscoping. It will be wrong somewhere, so being wrong was made cheap. Put one frame right, and the frames around it are found again from both sides; what you set by hand is never touched.
- **Objects of a render, by a click.** A 3D program knows which object is in which pixel and writes it into its EXR file (Cryptomatte). Matte From Objects cuts any of them out with exact edges, without a key or a mask: click the ones you want in the picture, where each wears a colour of its own while you choose.
- **Time, bent.** Echo leaves copies of a layer behind it. Posterize Time makes smooth motion choppy, on purpose this time. Time Displacement lets every part of the picture live in a moment of its own.
- **Frames nobody shot.** Slowed-down film gets new frames, made from where every pixel was going, and film with a short exposure gets the blur of an open shutter. It is the one place where the program makes things up.
- **Effects that draw.** Scribble fills a mask to and fro as a hand would, Running Lights go along an outline with a tail behind them, Writing Brush leaves a line where its point has been, Spreading Rings come out of a point as circles, polygons or stars, and Numbers and Timecode write on the layer. There are more kinds of noise and of cells as well: smoke that swirls, threads along a flow, blocks, veins, terraces, diamonds and facets. Every one of these effects is in [`examples/generated.mish`](examples/generated.mish).
- **A picture pulled by its outlines.** Reshape turns one outline in the picture into another: both are masks, corners go to corners, and nothing beyond a third mask moves. Smear pulls a part of the picture along a path. Enlarge with Details makes a small picture larger with its lines still sharp, and does it by arithmetic: there is no trained network in it and no file of weights. Magnify has blending modes now. See [`examples/outlines.mish`](examples/outlines.mish).
- **Grain and noise.** Made, matched to another layer or taken away, with Median and Dust & Scratches for what is left. Noise for those who miss film, Remove Grain for those who had to shoot on it.
- **Rolling shutter.** Houses that lean over in a pan stand upright again. Houses that lean in real life are not covered.
- **Sound you can see.** Sound Spectrum and Sound Wave draw what is heard as bars, a line or dots: along a line, around a circle or along a mask. Yes, the jumping bars under every song on the internet. Music has no picture to draw on, so the bars get a layer of their own.
- **Cleaner mattes.** Holes are closed and specks taken out, an edge is moved in or out and softened, a matte is taken from another layer, channels change places, and a black background is taken away as light. Keys move and soften their own edge now, and Steady Matte quiets an edge that trembles from frame to frame and leaves alone what really moves.
- **Three more blurs, and a lens with depth.** Box Blur; Channel Blur, with a radius of its own for red, green, blue and opacity; Edge-Preserving Blur, which smooths skin and noise and stops at edges. Lens Blur can take its strength from a depth map: any layer will do, and you say which depth is in focus.
- **Letters as masks, curves by their points.** Layer → Create Masks from Text turns the letters of a text into masks, one for each of their outlines. And the pen draws a curve by its points alone, if you like, with no handles to pull: points put on a circle give a circle.
- **Keyframes you can hit.** They are larger on the timeline, and their form says what they do: a point where the value goes evenly, a curve where it is eased, a wall where it is held. A drag draws a rectangle around them, Shift makes them stick to others and to markers, Alt stretches them, Ctrl or ⌘ takes a copy along; they are reversed, played there and back, spaced evenly or staggered, layer after layer.
- **Whom to blame for a slow frame.** A stopwatch in the Effect Controls shows how long each effect of a layer takes, with a bar for its share of the slowest one. Large shapes and masks are a suspect less often now: they are drawn about twice as fast, because of a figure as large as the frame only the tiles along its edge go to the graphics card as pixels. “About”, because the machine that [measured it](docs/BENCH.md) was busy with other things.
- **Out in more ways.** The render queue writes HEVC and AV1 with 10 bits, VP9 and ProRes 4444 with a transparent background, every ProRes and DNxHR, GIF, APNG, WebP, and EXR with every layer by itself. A file with several sound tracks, the game on one and the microphone on another, plays the ones you choose.
- **And the small things.** The resolution and the zoom are lists under the picture. A size you typed for a composition stays in the list once you save it, in every project. The ends of the work area can be dragged again: the ruler had been lying on top of them.

That is the short version. The long one is the [changelog](CHANGELOG.md).

| | |
|---|---|
| ![A drawn woman holds up a blank card in front of a green screen](docs/screenshots/greenscreen-shot.png) | ![The same shot keyed: an evening with lights behind her and “Open tonight” on the card, the key and the edge of its matte beside the picture](docs/screenshots/greenscreen.png) |
| **A green screen, before.** [`examples/greenscreen.mish`](examples/greenscreen.mish) as it was shot. The actress is drawn, so nobody had to iron a green sheet. | **And after.** The key, the edge of its matte, an evening behind her and a title that goes with the tracked card. Open it and take it apart. |

![Four themes side by side, each with letters of its own, a picture behind the panels and a drawing in the title bar](docs/screenshots/themes.png)

**Four of the themes.** Every theme that is more than a set of colours has letters of its own now, and all but three have a picture behind the panels: mostly paintings and prints, now and then a patent drawing or a paper cut by Hans Christian Andersen. The three without one say why in the [list of sources](assets/themes/pictures/SOURCES.md), where every picture says where it is from. All of them belong to everybody: Wang Ximeng painted his mountains in 1113, so the copyright has had time to run out. Each is toned to its theme until the text over it reads as before. The Great Wave has been about to fall on those boats since about 1830, and it is not going to fall on your keyframes either.

The drawings were made again, and there are fewer of them. A theme used to put a row of coloured figures into the title bar, which on a program for work looked like a sheet of stickers. Now it has one mark there, a line drawing in the colour of the theme, and under it a band: the stripes of its flag, an ornament that its people know as theirs, such as the waves of Japan and the embroidery of Ukraine, or a plain line. The punk themes are print made by hand instead: Zine is typed and photocopied, Acid is two fluorescent inks on black paper. Came for the colours only? The switch “Look of the theme” under the list takes letters, picture and drawings away.

All in all there are more than seventy themes: graphite, black and light for those who came to work; known ones such as Catppuccin, Tokyo Night, Dracula and Nord; and dozens with a look of their own, for holidays, countries, peoples, faiths, views, pride, furries and punks. Or put a picture of yours behind the panels.

### Everything, by area

| | |
|---|---|
| ![Graph editor with the curves of a title's position and opacity](docs/screenshots/graph.png) | ![The light theme in Russian, a layer with its handles and motion path](docs/screenshots/window-light-ru.png) |
| **Animation.** Keyframes with Bezier easing, a graph editor for values and speeds, motion paths and layer handles in the viewer. | **Interface.** Themes from plain graphite to a fox in the corner and the Great Wave behind the timeline; fourteen languages; size and fonts to your liking; workspaces, a shortcut editor, everything reachable from the keyboard. |

![Shapes with gradients and dashes, and a soft mask with its path in the viewer](docs/screenshots/shapes.png)

![Effects of light: gradients, a shadow under a title, and a glow with its settings beside it](docs/screenshots/effects.png)

| | |
|---|---|
| ![Ten operations on paths: a trimmed circle, a flower of copies, merged and offset shapes, waves, a twist](docs/screenshots/operations.png) | ![Lines that get thinner towards their ends or go in waves](docs/screenshots/lines.png) |
| **Operations on paths.** Trim, repeat, merge, offset, round, zig-zag, pucker, twist and wiggle, all with keyframes. | **Strokes.** Even, tapered or in waves, with dashes and gradients. |

- **Layers:** footage, solids, text, null and adjustment layers, compositions in compositions; 38 blending modes, track mattes, parents, motion blur that gets finer with speed; copying, reordering, splitting, trimming, snapping, aligning.
- **Keyframes:** on the timeline their form says how a value comes and how it goes on: evenly, eased or held. They are selected in a rectangle, also on closed layers; with Shift they stick to others and to markers, with Alt they are stretched, with Ctrl or ⌘ a copy goes and they stay. K sets one where the playhead is, and one set in the middle of a movement does not change it. They are reversed, played there and back, spaced evenly and staggered from layer to layer.
- **Shapes and masks:** rectangles, ellipses, polygons, stars and a pen, with fills, strokes, dashes and gradients; masks in every mode with feather, also vertex by vertex, and expansion; paths change shape over time. A curve is drawn with handles or by its points alone. Figures become paths, the letters of a text become masks, and several vertices are scaled and turned together. Edges are exact at any size.
- **Effects:** more than a hundred, and what each one does is written in [docs/EFFECTS.md](docs/EFFECTS.md). A whole grade in one effect, levels, curves and automatic tones, each with a histogram to go by; shadows and highlights, hue and saturation, exposure, colour balance, photo filter, tint, tritone, inversion and LUT files; brightness and contrast, vibrance, a channel mixer, black and white with a weight for each colour, gamma, pedestal and gain, selective colour, equalized tones, a circle of colours laid over the tones, and one colour changed, replaced or left alone; glow, drop shadow, fill and gradients of two and four colours; nine blurs, among them one by the brightness of another layer, one that stops at edges and a lens that reads a depth map, sharpening and a blur made from the motion in the picture; noise, grain that is added, matched and removed, median, dust and scratches; wipes, an iris, blinds, a dissolve in blocks and cards that turn, mirror, offset, tiles, and noise that is fractal, swirls like smoke or lies in threads; bulge, twirl, waves, ripples, turbulence, a lens, a magnifying glass, corner pins, a displacement map, one outline turned into another, a smear along a path, enlarging that keeps lines sharp, a correction for the rolling shutter and thirteen ready bends; checkerboard, grid, ellipse, beam, cells, lightning, lens flare, spreading rings, lights that run along an outline, a scribble that fills a mask, a brush that writes, numbers, timecode and sound as bars or as a wave; a stroke that draws itself along masks. Every number, colour and curve has keyframes. Effects are found by name, dragged onto a layer or put on an adjustment layer, and kept as presets, and a stopwatch says how long each one takes.
- **Keying:** a green, blue or red screen is taken away as light, so hair, glass and shadows stay without its colour; keys by a colour, a range of hues, brightness or the difference to another layer, each with an edge it moves and softens itself, those by brightness and by a range with a histogram above them; spill removal, a view of the matte, and a pipette beside every colour. A matte is cleaned of holes and specks, its edge is moved, softened and held steady from frame to frame, or it is taken from another layer or from the objects of a 3D render; channels change places or become hue, saturation and lightness, and a black background is taken away as light. [`examples/greenscreen.mish`](examples/greenscreen.mish) is a whole shot done this way.
- **Text:** the fonts of the system with a search and the shipped IBM Plex; lines of text and paragraphs in a box, aligned or justified, with indents and spacing; from right to left too, and letters a font lacks come from another; vertical text, emoji in colour, small capitals, OpenType features and the axes of variable fonts. Marked letters have a look of their own. A project says which of its fonts are missing.
- **Text in motion:** letters, words or lines move, turn, fade and take colours one after another, by a range or at random, with eleven ready animations; text along a path, text that changes over time, and shapes or masks made of text.
- **Tracking:** one or two points of a film or a composition are followed through its frames, and a layer or a new null goes along: its position, and with two points its rotation and scale too. Where a point is lost, it stops and says why, and you put it right by hand. A picture is held in place by a point, a mask goes along with what is inside it or changes its shape with it, and a shaky film is stabilised without any points.
- **Operations on paths:** trim paths, repeater, merge, offset, round corners, zig zag, pucker and bloat, twist, and two kinds of wiggle.
- **Project:** folders, search, whole folders imported at once, image sequences found by themselves. An SVG file comes in as a composition with shape layers, and a list says what of it shapes could not hold. A size of your own for compositions is kept in the list, for every project. A double click on a `.mish` file opens it.
- **Time:** stretch, also by the end of a layer dragged with Alt, reverse, freeze frame and time remapping with keyframes; slowed or hurried film is blended from its frames or, at a second click, gets new ones made from the motion in it; echoes, choppy motion and a picture with parts from different moments; markers on compositions and layers.
- **Viewer:** rendered on the GPU and never read back; zoom and resolution chosen under the picture, region of interest, guides, safe zones, channels, exposure, comparison with a snapshot, and the whole screen for the picture alone.
- **Colour:** 8, 16 or 32 bits, mixing in linear light, colour management with ACES 2.0 and a colour space for every file.
- **Media:** H.264, HEVC, AV1, VP9, ProRes, DNxHR and more, decoded in hardware where possible, in a process of its own, so a broken file does not take the project down. Frame-accurate, also with a variable frame rate.
- **Sound:** plays in step with the picture, with keyframed levels, meters and waveforms in the timeline; two effects draw it as bars or as a wave, for music without a picture too.
- **Expressions:** the value of a property as a short script, with a link to another property made by dragging. Mistakes are shown on their line, and common After Effects expressions work as they are.
- **Export:** H.264, HEVC and AV1, VP9 with transparency, ProRes, DNxHR, GIF, APNG, WebP, PNG, EXR with layers and WAV from a render queue or the command line.
- **Without shortcuts:** empty panels have buttons to go on with, a right click on the picture has a menu, any command can be looked for by its name, and the line at the bottom says what the mouse does where it is.
- **Safety:** every edit goes into a journal and is there again after a crash, also in a project that was never saved. Earlier versions are kept while you work and with every save. A project open in another window opens as a copy.
- **Updates:** looked for at the start or only when you ask, as you chose at the first run. A newer version is downloaded from the window that tells of it, checked against a list of checksums that we sign, and takes the place of the old one when the program closes; if that goes wrong, the old one comes back. `mish --update` does the same from a terminal or a script. How it works, and how to check a release by hand: [docs/PACKAGING.md](docs/PACKAGING.md#updates-from-inside-the-program).
- **Languages:** English, Russian, Ukrainian, Kazakh, German, Spanish, French, Italian, Portuguese, Chinese, Japanese, Korean, Hindi and Arabic. Except for the first two, nobody who speaks them has read the translations yet: corrections in `crates/mish-app/i18n` are welcome.

Next in line: 0.2.2 with a brush, a clone stamp, an eraser, a brush that pushes the picture and warps on a mesh; then 0.3.0 with projects from After Effects and with PSD, Lottie, AI and PDF files. SVG was planned for 0.3.0 and did not wait: it is in 0.2.1. After that: 3D, planar and camera tracking, OpenFX. The [roadmap](docs/ROADMAP.md) is cut into releases, and each one is out as soon as its tasks are closed, so nothing waits for everything.

## Download

**[MISH Effects 0.2.1](https://github.com/SANYECHKA-DEVELOPMENT/mish-effects/releases/tag/v0.2.1)**, the third release, still an alpha:

| System | File |
|---|---|
| macOS, Apple silicon (M1 and newer) | [.dmg for Apple silicon](https://github.com/SANYECHKA-DEVELOPMENT/mish-effects/releases/download/v0.2.1/MISH-Effects-0.2.1-macos-arm64.dmg) |
| macOS, Intel | [.dmg for Intel](https://github.com/SANYECHKA-DEVELOPMENT/mish-effects/releases/download/v0.2.1/MISH-Effects-0.2.1-macos-x86_64.dmg) |
| Windows 10 and 11, 64 bits | [installer](https://github.com/SANYECHKA-DEVELOPMENT/mish-effects/releases/download/v0.2.1/MISH-Effects-0.2.1-windows-x86_64-setup.exe) |
| Ubuntu 22.04, Debian 12 and newer | [.deb](https://github.com/SANYECHKA-DEVELOPMENT/mish-effects/releases/download/v0.2.1/mish-effects-0.2.1-linux-x86_64.deb) |
| Fedora | [.rpm](https://github.com/SANYECHKA-DEVELOPMENT/mish-effects/releases/download/v0.2.1/mish-effects-0.2.1-linux-x86_64.rpm) |
| Other Linux, 64 bits | [.tar.gz](https://github.com/SANYECHKA-DEVELOPMENT/mish-effects/releases/download/v0.2.1/mish-effects-0.2.1-linux-x86_64.tar.gz) |

All that is [new](#new) is in these files. Coming from an older version? 0.1.0 can only tell you about a newer one, so fetch this one by hand, once. 0.2.0 offers 0.2.1 itself: “Download and install” in the window that tells of it.

**The system will ask first,** because the installers are not signed for money yet. macOS: open it once, let it refuse, then System Settings → Privacy & Security → Open Anyway. Windows: More info → Run anyway.

Save often and keep a copy of what matters: this is an alpha. To try something at once, open a project from [examples](examples).

All files, their checksums and the source of every library inside are on the [page of the release](https://github.com/SANYECHKA-DEVELOPMENT/mish-effects/releases/tag/v0.2.1). How they are built and tested: [docs/PACKAGING.md](docs/PACKAGING.md).

## Build from source

Requirements: Rust 1.97 (pinned by `rust-toolchain.toml`, rustup installs it) and the development files of FFmpeg 9.1.

```sh
cargo build -p mish-media-helper            # reads and writes media; the application looks for it
cargo run -p mish-app -- examples/opener.mish
cargo run -p mish-cli -- render --project examples/hello.mish --comp Main --frame 0 --out frame.png
cargo xtask ci                              # everything CI checks
```

- **Linux**: the Vulkan driver, X11, Wayland and ALSA headers and libclang, for example `mesa-vulkan-drivers libxkbcommon-dev libwayland-dev libx11-dev libxcursor-dev libxrandr-dev libxi-dev libasound2-dev libclang-dev`, and FFmpeg 9.1 with `FFMPEG_DIR` naming its folder.
- **macOS**: Xcode command line tools and `brew install ffmpeg`.
- **Windows**: the MSVC toolchain, LLVM (`LIBCLANG_PATH`), and a shared build of FFmpeg 9.1 named by `FFMPEG_DIR`.

## What does not work yet

There is no 3D, no painting on layers, no puppet, no particles, no layer styles and no plugins. Projects of After Effects are not opened, and neither are PSD or Lottie files. SVG files are, but without their text, pictures, patterns, masks and filters. The tracker follows points and outlines, not planes, faces or cameras, and an outline it finds is a hard one: hair still wants a feather from you. Of what the 0.2 releases promise, the brush, the clone stamp, the eraser, the brush that pushes the picture and warps on a mesh are still missing. A project saved in 0.2.1 opens in 0.2.0 as well, where the effects it does not know stay in the project and are not drawn. Neither opens in 0.1.0; one from 0.1.0 opens in both.

On Windows the program does not write VP9 yet: the FFmpeg in that package comes without it.

Not all that works is fast. A long row of echoes, time displacement, the removal of grain, the correction of the rolling shutter and a lens blur by a depth map do not keep up with 4K film played at full speed. What came last, the grade, the distortions by outlines, the effects that draw, and the colour effects and transitions of 0.2.1, was timed in 4K too and keeps up at ordinary values; that is one run on one graphics card, so hold us to it loosely. The measurements are in [docs/BENCH.md](docs/BENCH.md), the unflattering ones too.

Not all of it has been tried by anybody but us. The installers carry no signature that macOS or Windows knows: the checksums of a release are signed with a key of our own, which impresses neither. Nobody has installed one on a clean Windows 10 yet. The update from inside the program was gone through by hand on Windows 11, installed for one person and for everybody; what it does when the administrator says no, nobody has tried. Matte From Objects has only ever met files that our own tests wrote, which is a polite audience, and nobody has timed it in 4K. Twelve of the fourteen translations have never met a person who speaks the language.

[docs/PARITY.md](docs/PARITY.md) lists 515 functions of After Effects and the state of each: 315 are ready, and with those done in part counted as halves that makes 65 %. Not one has been compared with a frame rendered by After Effects yet: the scenes and the script are ready ([docs/FIDELITY.md](docs/FIDELITY.md)) and wait for someone who has it.

## Found a bug?

Tell us in [Issues](https://github.com/SANYECHKA-DEVELOPMENT/mish-effects/issues): [open a new one](https://github.com/SANYECHKA-DEVELOPMENT/mish-effects/issues/new). English or Russian, whichever you like. It helps to know:

- what you did, what happened, and what you expected instead;
- the version, in the lower right corner of the window, and the graphics card, in the lower left;
- your system: macOS, Windows or Linux, and which version of it.

A screenshot or the project file makes it much quicker. Issues are public, so leave out what is private. Ideas and wrong translations are welcome there too.

A security hole is the one thing not to put there: [report it privately](https://github.com/SANYECHKA-DEVELOPMENT/mish-effects/security/advisories/new), on the Security tab under “Report a vulnerability”. What counts and what helps is in [SECURITY.md](SECURITY.md).

## Contributing

Everyone is welcome. Most wanted: a Linux machine with an AMD or Intel graphics card, and somebody with After Effects to render the reference frames. Everybody works in a branch of their own, and what passes the checks on all systems goes to `main` by itself.

Want to be one of the group? [Write to us](https://github.com/SANYECHKA-DEVELOPMENT/.github/blob/main/JOIN.md).

See [CONTRIBUTING.md](CONTRIBUTING.md), the architecture in [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md), the roadmap in [docs/ROADMAP.md](docs/ROADMAP.md) and the design decisions in [docs/adr](docs/adr).

<a id="team"></a>

## Who made it

MISH Effects is made by **[SANYECHKA DEVELOPMENT](https://github.com/SANYECHKA-DEVELOPMENT)**. Who we are and what comes next is on the page of the group.

<p align="center">
  <img alt="Two girls in winter jackets on a bench, each with a can of Revo" src="docs/images/revo.jpg" width="360">
</p>

<p align="center"><em>Jasmine (jasmine) and TopNots (TopNots). Based on a real photo.</em></p>

**How it all began.** January, eleven below zero. Jasmine and TopNots are making a birthday film for Boris the cat: twelve seconds, the title “Boris is 5” and a modest amount of sparkles. In the second hour of rendering the laptop gets hot enough to fry an egg on and passes out. The solution is obvious: carry it outside and stand it in a snowdrift.

It works. In the snowdrift the render goes twice as fast, and the fan is silent for the first time in a year. All that is left is to sit next to it until it is done. The kiosk provides two cans of Revo to warm their hands on, straight from the fridge, as it turns out.

At 99 % a pigeon lands on the space bar. The render pauses, and while the pigeon is being talked into leaving, the battery freezes and the laptop goes dark. That is when Mrs Luda from the ground floor walks by, and since they are sitting there anyway, they ask her for a photo. She takes it, looks at the snowdrift, the laptop and the pigeon, and says: “Well, write a program of your own, if that one doesn’t work.”

So they did. In MISH Effects the space bar does not stop a render, work comes back even after the battery has died, and snow is not a system requirement. Boris never got to see his film, but those close to him say he holds no grudge.

<sub>The photo is real. We cannot vouch for the pigeon.</sub>

## License

MISH Effects is free software under the [GNU General Public License v3.0 only](LICENSE) (`GPL-3.0-only`). You may use, study, share and modify it; if you distribute it or a modified version, you must do so under the same license and with the source code. Third-party notices: [THIRD_PARTY.md](THIRD_PARTY.md).

---

**MISH Effects is an independent project.** So independent that it does not even have a subscription. No monthly fee, no cancellation fee, no “are you sure you want to leave?”.

Adobe did not make it, did not endorse it and was not asked. We are not affiliated with them, and we sleep like babies. After Effects is a trademark of Adobe. They can keep it, we have effects of our own. 💅

> [!IMPORTANT]
> <p align="center">
>   <picture>
>     <source media="(prefers-color-scheme: dark)" srcset="docs/images/last-word-dark.svg">
>     <img alt="🖕 Adobe fuck you! 🖕" src="docs/images/last-word-light.svg" width="480">
>   </picture>
> </p>

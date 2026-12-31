# Contributing

Everybody works in the same way, whether they own the project or have come today:

1. **Take a task.** They are all in [Issues](https://github.com/SANYECHKA-DEVELOPMENT/mish-effects/issues): `good first issue` is a good place to begin. Assign it to yourself, or write a comment that you take it. If it is not there yet, open one first, unless it is a small fix.
2. **Make a branch** for that one task, in this repository or in your fork, and open a pull request early, as a draft if it is not ready: then others see what you touch. Write `Closes #12` in it.
3. **It is tried on Linux** in some minutes. When it is green and somebody has read it, press **Merge when ready**. The queue puts it together with what is in front of it, tries that on Linux, Windows and the Mac with Apple silicon, and moves `main`. You need not take in `main` by hand, unless GitHub shows a conflict.

What to know about the code before you begin is in [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md). [docs/ROADMAP.md](docs/ROADMAP.md) says what comes when.

Before a pull request:

1. `cargo xtask ci` passes (fmt, clippy with no warnings, tests, cargo deny, dependency layers).
2. A fixed bug comes with a test that failed before the fix.
3. A change to pixels comes with a reference image or a formula test; tolerances are never loosened to make a test pass.
4. No code, icons, presets or help text from Adobe products. Third-party trade names (for example vendor effect names) are not used in the interface.
5. Commits follow Conventional Commits, one idea per commit.
6. A feature reaches the window: with its control, undo, both languages and the keyboard. Until then the parity table says "частично" (partial).
7. Contributions are accepted under the project license, GPL-3.0-only. New source files start with `// SPDX-License-Identifier: GPL-3.0-only`.

## Notes in the code

Unfinished work is marked where it is, so that others can find it and pick it up:

- `// TODO(#12): what and why`: not done yet; the number is that of the issue about it.
- `// FIXME: ...`: a known fault, with the conditions that show it.
- `// HACK: ...`: a way around someone else's fault, with the version and when it can go.
- `// NOTE: ...`: something easy to break that the code does not show.

Remove the note in the commit that settles it. A note does not replace the work: `todo!()`, `unimplemented!()` and controls that do nothing are not accepted. To list them: `git grep -nE "(TODO|FIXME|HACK)(\(|:)" -- crates xtask tools scripts`.

## Branches

- One task, one branch, some days at most. It is deleted once it is in `main`.
- `main` is moved by the merge queue alone, so it only has commits that were tested as they are, on Linux, Windows and macOS with Apple silicon. GitHub often has no machine for that Mac, so the queue asks for two kinds at once, takes the one that comes, and does not wait if neither does. The Mac with Intel that GitHub lends is slow and fails by itself one time in three, so it is not in the queue either. All four systems are tested every night, and a night that failed is told in an issue.
- Numbers of decision records are those of their issues. The schema of project files goes up by one with the change that needs it: if two raise it at once, the second one sees a conflict, and takes the next.

Architecture and rules: `docs/ARCHITECTURE.md`, roadmap: `docs/ROADMAP.md`, decisions: `docs/adr/`, feature status: `docs/PARITY.md`.

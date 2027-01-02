# SigmaOS-checkmate

3D chess game for SigmaOS — C++/Qt Quick 3D, local two-player and built-in opponent, four sculpted sets

**Status:** Implemented · rust · GPL-3.0-or-later

## Component Contract

- **Provides:** `sigmaos-checkmate`
- **Depends on:** none declared
- **Test evidence:** `GitHub Actions CI workflow present (.github/workflows)`

## Overview

![Checkmate with the Moss & Myth set, four moves into a game](screenshots/checkmate.webp)

3D chess for SigmaOS. Play a friend on the same computer or the built-in opponent, on four original sculpted sets. Built with C++ and Qt Quick 3D, following SigmaOS's theme and language.

![The four sets: Orbital Orders, Midnight Atelier, Moss & Myth and Candy Kingdom](screenshots/sets.webp)

Every set moves in its own manner. Orbital Orders hovers, banks into a glide and scans when chosen. Midnight Atelier is handled under flickering candlelight and tipped over when taken. Moss & Myth breathes, turns to watch a neighbour being picked, and leaps. Candy Kingdom wobbles like jelly and pops.

## Play

Click a piece, then a highlighted square. Right-drag to orbit the board and scroll to zoom. New game offers two players or the computer at three levels, as either color. Games have no clock and save after every move, and all the rules are in, draws by repetition and the fifty-move rule included.

| Key | Action |
| --- | --- |
| Arrow keys | Navigate squares |
| Space / Enter | Select or move |
| Escape | Cancel selection |
| Ctrl+Z | Undo |
| N | New game |
| F | Flip board |
| R | Reset camera |
| 1–4 | Switch piece set |
| B | Show or hide the moves |
| Tab | Show or hide the interface |
| ? | Show shortcuts |
| Q | Quit |

## Command line

These need no display and leave the saved game alone. Each takes `--json`.

```bash
checkmate inspect          # FEN, moves and result of the saved game
checkmate export > game.pgn
checkmate legal [FEN]      # legal moves, from the start or a position
```

## Build

Needs CMake, a C++17 compiler and Qt 6 with Quick 3D. On SigmaOS, `bin/build` installs whatever is missing.

```bash
bin/build
bin/test
build/checkmate open
```

## License

GPL-3.0-or-later.
## Documentation

Wiki documentation is available in the SigmaOS Wiki Staging repository:

- [SigmaOS Wiki Staging](https://github.com/AaryanSinghChauhan09/sigmaos-wiki-staging#SigmaOS-checkmate) - Full Wiki documentation for all SigmaOS components

## What's next

- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

Related SigmaOS **sigmaos** repositories:

- [SigmaOS-aether](https://github.com/AaryanSinghChauhan09/SigmaOS-aether) — Aether - visual theming app: wallpaper color extraction (median-cut palette) applied as desktop-wide themes (Wails)
- [SigmaOS-aether.nvim](https://github.com/AaryanSinghChauhan09/SigmaOS-aether.nvim) — Neovim aether plugin for SigmaOS
- [SigmaOS-amiga-screensaver](https://github.com/AaryanSinghChauhan09/SigmaOS-amiga-screensaver) — Amiga demo screensaver component — plays packaged FS-UAE demo disks under /usr/share when selected in Appearance > Branding > Screensaver
- [SigmaOS-app-env](https://github.com/AaryanSinghChauhan09/SigmaOS-app-env) — Application runtime environment manager — sandboxed app profiles (env vars, filesystem mounts, network access, resource hints) that generate launch commands
- [SigmaOS-arch](https://github.com/AaryanSinghChauhan09/SigmaOS-arch) — arch(1)-compatible machine hardware name printer

## Links

- [Repository](https://github.com/AaryanSinghChauhan09/SigmaOS-checkmate)
- [README](../README.md) · [AGENTS](../AGENTS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [SigmaOS Fleet Registry](https://github.com/AaryanSinghChauhan09/SigmaOS)
- [SigmaOS Documentation](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki)

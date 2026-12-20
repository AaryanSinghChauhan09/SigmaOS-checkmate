# SigmaOS checkmate

> Forked from SigmaOS/checkmate (MIT). See `SIGMAOS_FORK.md`.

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

MIT.
## Documentation

Wiki documentation is available in the SigmaOS Wiki Staging repository:

- [SigmaOS Wiki Staging](https://github.com/AaryanSinghChauhan09/sigmaos-wiki-staging#SigmaOS-checkmate) - Full Wiki documentation for all SigmaOS components

## See Also

Related SigmaOS **sigmaos** repositories:

- [SigmaOS-aether](https://github.com/AaryanSinghChauhan09/SigmaOS-aether) — SigmaOS-aether
- [SigmaOS-aether.nvim](https://github.com/AaryanSinghChauhan09/SigmaOS-aether.nvim) — SigmaOS-aether.nvim
- [SigmaOS-amiga-screensaver](https://github.com/AaryanSinghChauhan09/SigmaOS-amiga-screensaver) — SigmaOS-amiga-screensaver
- [SigmaOS-app-env](https://github.com/AaryanSinghChauhan09/SigmaOS-app-env) — SigmaOS-app-env
- [SigmaOS-archs](https://github.com/AaryanSinghChauhan09/SigmaOS-archs) — SigmaOS-archs

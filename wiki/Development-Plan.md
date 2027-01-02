# SigmaOS-checkmate — Development Plan

> **Last Updated:** 2027-01-02 · **Domain:** Desktop Environment, Wayland, Display & Theming · **Maturity:** `Implemented`

## 1. Current State & Contract

- **Description:** 3D chess game for SigmaOS — C++/Qt Quick 3D, local two-player and built-in opponent, four sculpted sets
- **Language / Scope:** `Rust` (1 source files, 96 non-empty LOC, 2 test files)
- **Provides:** `sigmaos-checkmate`
- **Depends On:** None declared
- **Test Evidence:** GitHub Actions CI workflow present (.github/workflows)

## 2. Open-Source OS Parity Benchmarks

External distributions are referenced strictly as engineering benchmarks; shipped `SigmaOS-checkmate` code and docs remain 100% SigmaOS-branded (`GPL-3.0-or-later`).

- **Fleet Domain Benchmarks:** Omarchy Hyprland UX, Sway/River, KDE Plasma, Linux Mint Cinnamon, GTK/Qt/Kvantum theming, greetd/SDDM.
- **Debian / Stable Baseline:** Debian Desktop Tasks (`tasksel`), XDG Base Directory compliance, and PipeWire + WirePlumber audio
- **Cross-Distro Inspiration:** Mint Cinnamon/XApp, Pop!_OS `COSMIC`/`pop-shell`/`hidpi-daemon`, elementary Pantheon HIG, and Bodhi `Moksha`/low-RAM ergonomics
- **Domain Engineering Rule:** Keep themes/keybindings declarative and swappable; bundle assets offline without external CDNs.

## 3. Phased Development Roadmap

### Phase 1 — Active Milestone
- Maintain test parity and close open OS parity gaps

### Phase 2 — Open-Source OS Parity & Hardening
- Verify config schema validation and theme-swap dry-run tests.
- Ensure GTK/Qt/icon/font/cursor parity across SigmaOS distro personas.

### Phase 3 — Fleet Integration & Release Readiness
- Keep `COMPONENT.toml` (`provides`/`depends_on`) and `tools-sigmaos.sh` synced with `SigmaOS/COMPONENTS.toml`.
- Maintain AAA + FIRST unit and `tests/` CLI integration tests (including deterministic failure-path tests).
- Sync `STATUS.md`, `CHANGELOG.md`, and `wiki/` to `origin/main` and `<repo>.wiki.git`.

## 4. Verification Gate

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo build
cargo test
```

## 5. See Also

- [Home](Home.md)
- [README](../README.md) · [STATUS](../STATUS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [Future Plan: Linux & BSD Parity](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki/Future-Plan-Linux-and-BSD-Parity)
- [Competitor Parity & Gap Matrix](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki/Competitor-Parity-And-Gap-Matrix)

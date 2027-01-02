# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.53.7](https://github.com/emu198x/atari-5200/compare/emu198x-common-atari-5200-v0.53.6...emu198x-common-atari-5200-v0.53.7) - 2027-01-02

### Fixed

- *(atari-5200)* make left and up work on the sticks

## [0.53.6](https://github.com/emu198x/atari-5200/compare/emu198x-common-atari-5200-v0.53.5...emu198x-common-atari-5200-v0.53.6) - 2026-12-31

### Fixed

- stop memory growing while an Atari 5200 plays

## [0.53.5](https://github.com/emu198x/atari-5200/compare/emu198x-common-atari-5200-v0.53.4...emu198x-common-atari-5200-v0.53.5) - 2026-12-29

### Performance

- run the Atari 5200 with half the processor time

## [0.53.4](https://github.com/emu198x/atari-5200/compare/emu198x-common-atari-5200-v0.53.3...emu198x-common-atari-5200-v0.53.4) - 2026-12-22

### Fixed

- show the project's homepage on crates.io

### Changed

- First release under the `emu198x-common-atari-5200` name. Until now the crate was
  `common-atari-5200`, versioned with the Emu198x suite and unpublished.

## [0.2.0](https://github.com/emu198x/emu198x/releases/tag/machine-atari-5200-v0.2.0) - 2026-06-04

### Added

- 6502 group on the shared debug tools (8 machines + Atari 800XL)
- *(borders)* atari-gtia — canonical TV-visible 384x288 frame
- extract Atari 5200 SuperSystem from donor codebase

### Fixed

- Atari 5200 boots Pac-Man end-to-end to its menu screen
- *(6502)* move items before the test module (clippy items_after_test_module)

### Other

- *(release)* independent per-machine versioning, baseline 0.2.0
- rustfmt the workspace clean
- workspace clippy autofix sweep

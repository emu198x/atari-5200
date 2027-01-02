# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.54.5](https://github.com/emu198x/atari-5200/compare/emu198x-runtime-atari-5200-v0.54.4...emu198x-runtime-atari-5200-v0.54.5) - 2027-01-02

### Fixed

- *(atari-5200)* make left and up work on the sticks

## [0.54.4](https://github.com/emu198x/atari-5200/compare/emu198x-runtime-atari-5200-v0.54.3...emu198x-runtime-atari-5200-v0.54.4) - 2026-12-31

### Dependencies

- updated the following local packages: emu198x-common-atari-5200, emu198x-machine-atari-5200-ca018087, emu198x-machine-atari-5200-ca020108, emu198x-machine-atari-5200-ca021374

## [0.54.3](https://github.com/emu198x/atari-5200/compare/emu198x-runtime-atari-5200-v0.54.2...emu198x-runtime-atari-5200-v0.54.3) - 2026-12-30

### Performance

- run the Atari 5200 with 5% less processor time

## [0.54.2](https://github.com/emu198x/atari-5200/compare/emu198x-runtime-atari-5200-v0.54.1...emu198x-runtime-atari-5200-v0.54.2) - 2026-12-29

### Performance

- run the Atari 5200 with half the processor time

## [0.54.1](https://github.com/emu198x/atari-5200/compare/emu198x-runtime-atari-5200-v0.54.0...emu198x-runtime-atari-5200-v0.54.1) - 2026-12-22

### Fixed

- show the project's homepage on crates.io

## [0.54.0](https://github.com/emu198x/atari-5200/compare/emu198x-runtime-atari-5200-v0.53.4...emu198x-runtime-atari-5200-v0.54.0) - 2026-12-22

### Added

- [**breaking**] recognise ROMs by checksum and move to shell 0.45

## [0.53.4](https://github.com/emu198x/atari-5200/compare/emu198x-runtime-atari-5200-v0.53.3...emu198x-runtime-atari-5200-v0.53.4) - 2026-12-18

### Fixed

- require the Atari 5200 BIOS

### Changed

- First release under the `emu198x-runtime-atari-5200` name. Until now the crate was
  `runtime-atari-5200`, versioned with the Emu198x suite and unpublished.

## [0.2.0](https://github.com/emu198x/emu198x/releases/tag/runtime-atari-5200-v0.2.0) - 2026-06-04

### Added

- 6502 group on the shared debug tools (8 machines + Atari 800XL)
- *(parity)* Atari 5200 / 7800 / 800XL operational parity

### Other

- *(release)* independent per-machine versioning, baseline 0.2.0
- rustfmt the workspace clean

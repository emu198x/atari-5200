# atari-5200

The Atari 5200 family: shared 5200 wiring, the three console revisions, and the headless runtime.

| Crate | Registry |
|---|---|
| [`emu198x-common-atari-5200`](crates/emu198x-common-atari-5200) | [crates.io](https://crates.io/crates/emu198x-common-atari-5200) |
| [`emu198x-machine-atari-5200-ca018087`](crates/emu198x-machine-atari-5200-ca018087) | [crates.io](https://crates.io/crates/emu198x-machine-atari-5200-ca018087) |
| [`emu198x-machine-atari-5200-ca020108`](crates/emu198x-machine-atari-5200-ca020108) | [crates.io](https://crates.io/crates/emu198x-machine-atari-5200-ca020108) |
| [`emu198x-machine-atari-5200-ca021374`](crates/emu198x-machine-atari-5200-ca021374) | [crates.io](https://crates.io/crates/emu198x-machine-atari-5200-ca021374) |
| [`emu198x-runtime-atari-5200`](crates/emu198x-runtime-atari-5200) | [crates.io](https://crates.io/crates/emu198x-runtime-atari-5200) |

Part of [Emu198x](https://github.com/emu198x/emu198x), a family of
cycle-accurate retro-computing emulators. Used by the Emu198x Atari 5200 binary and the browser fleet.

The runtime recognises the ROMs in MAME's `a5200` and `a5200a` sets by checksum,
so it finds them in the ROM directory as zips or loose files under any name.

Each crate is versioned on its own and bumps only when it changes. Releases go
through release-plz: merging its release pull request tags the crate and
publishes it.

Licensed GPL-2.0-or-later.

#!/usr/bin/env python3
"""Build the synthetic, fully-free Atari 5200 BIOS images.

The 5200 needs its manufacturer's BIOS to start, and that ROM cannot be copied
to a public CI runner. So the claim that matters most — "does this machine
start at all" — is the one public CI can least often check.

A synthetic BIOS image answers a weaker but real version of it. The machine
crate takes its ROM as bytes, so the ROM socket can hold code this project
wrote. That proves the reset vector is fetched, the ROM is readable where the
memory map says it is, the CPU executes, the video chip takes its programming,
and a frame reaches the framebuffer.

**It does not prove the manufacturer's firmware boots.** That is a different
and stronger claim, available only where the real ROM may be distributed. The
two should be worded differently wherever they are reported.

Three images:

- `atari-5200-bios.rom` sets a colour and spins.
- `atari-5200-bios-control.rom` spins immediately without touching any
  hardware. It is what "the firmware never ran" looks like, and it renders
  black, which is what makes the expected colour evidence rather than a value
  someone liked the look of.
- `atari-5200-bios-handover.rom` jumps through the cartridge's start address,
  so a cartridge can run. It pairs with
  `test-data/synthetic-cartridges/atari-5200-plate.s`.

Run with no arguments to write every image; `--check` rebuilds and compares
instead, for CI. This script needs only Python.
"""

from __future__ import annotations

import argparse
import sys
from pathlib import Path


def atari5200_bios() -> bytes:
    """Atari 5200 BIOS socket ($F800-$FFFF).

    ANTIC's DMA is off at power-on, so with no display list fetched the
    whole raster shows GTIA's background register, `COLBK` at `$C01A`. That
    makes its frame come out entirely uniform.
    """
    rom = bytearray(b"\xFF" * 0x800)
    rom[:9] = bytes([
        0x78,                     # sei
        0xA9, 0x44,               # lda #$44
        0x8D, 0x1A, 0xC0,         # sta $C01A   COLBK
        0x4C, 0x06, 0xF8,         # jmp $F806
    ])
    rom[0x7FC:0x7FE] = bytes([0x00, 0xF8])     # reset vector -> $F800
    return bytes(rom)


def atari5200_bios_handover() -> bytes:
    """The same socket, handing over to the cartridge.

    [`atari5200_bios`] proves the machine runs by setting a colour and
    spinning, which is what a boot-evidence fixture wants — and it means no
    5200 cartridge can ever start, because the reset vector lives in this
    socket and never leaves it.

    A real 5200 BIOS ends by jumping through the address the cartridge
    publishes at `$BFFE`. This does that and nothing else: no self-test, no
    RAM clear, no display setup, because anything more would be this fixture
    deciding what state a cartridge wakes up in.

    Pairs with `test-data/synthetic-cartridges/atari-5200-plate.s`.
    """
    rom = bytearray(b"\xFF" * 0x800)
    rom[:8] = bytes([
        0x78,                     # sei
        0xD8,                     # cld
        0xA2, 0xFF,               # ldx #$FF
        0x9A,                     # txs
        0x6C, 0xFE, 0xBF,         # jmp ($BFFE)   the cartridge's start address
    ])
    rom[0x7FC:0x7FE] = bytes([0x00, 0xF8])     # reset vector -> $F800
    return bytes(rom)


def atari5200_bios_control() -> bytes:
    rom = bytearray(b"\xFF" * 0x800)
    rom[:4] = bytes([0x78, 0x4C, 0x01, 0xF8])   # sei; jmp $F801
    rom[0x7FC:0x7FE] = bytes([0x00, 0xF8])
    return bytes(rom)


# name -> builder.
IMAGES = {
    "atari-5200-bios.rom": atari5200_bios,
    "atari-5200-bios-handover.rom": atari5200_bios_handover,
    "atari-5200-bios-control.rom": atari5200_bios_control,
}


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out-dir", type=Path, default=Path(__file__).parent)
    parser.add_argument(
        "--check",
        action="store_true",
        help="rebuild and compare instead of writing",
    )
    args = parser.parse_args()

    drifted = []
    for name, builder in IMAGES.items():
        path = args.out_dir / name
        image = builder()
        if args.check:
            if (path.read_bytes() if path.exists() else b"") != image:
                drifted.append(name)
        else:
            path.write_bytes(image)
            print(f"wrote {path} ({len(image)} bytes)")

    if drifted:
        print(f"images have drifted: {', '.join(drifted)}", file=sys.stderr)
        print("Run `python3 build-synthetic-firmware.py` and commit.", file=sys.stderr)
        return 1
    if args.check:
        print(f"images are current ({len(IMAGES)})")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

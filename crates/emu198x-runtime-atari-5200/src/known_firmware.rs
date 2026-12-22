//! The published dumps of the Atari 5200 firmware, by chip, size and SHA-1.
//!
//! The names and checksums are those of MAME's ROM sets `a5200` and `a5200a`.
//! `emu198x-shell` finds a chip by them whatever its file is called, on its own
//! or in a set's zip.

use emu198x_shell::{DumpPart, KnownFirmware};

use crate::profiles::{BIOS_FIRMWARE_ID, Model};

const ORIGINAL: DumpPart = DumpPart::whole(
    "co19156.u8",
    0x800,
    "6ad7a1e8c9fad486fbec9498cb48bf5bc3adc530",
);
const REVISION_A: DumpPart = DumpPart::whole(
    "co19156a.a8",
    0x800,
    "1d2a3f00109d75d2d79fecb565775eb95b7d04d5",
);

const FOUR_PORT: &[KnownFirmware] = &[KnownFirmware::new(BIOS_FIRMWARE_ID, &[ORIGINAL])];

/// Two-port consoles left the factory with revision A, but the original runs
/// more of the games.
const TWO_PORT: &[KnownFirmware] = &[
    KnownFirmware::new(BIOS_FIRMWARE_ID, &[REVISION_A]),
    KnownFirmware::new(BIOS_FIRMWARE_ID, &[ORIGINAL]),
];

pub(crate) const fn known_firmware(model: Model) -> &'static [KnownFirmware] {
    match model {
        Model::Ca018087 | Model::Ca020108 => FOUR_PORT,
        Model::Ca021374 => TWO_PORT,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_dump_is_for_an_image_its_model_takes() {
        for model in Model::ALL {
            let sources = model.firmware_sources();
            for entry in known_firmware(model) {
                assert!(
                    sources.iter().any(|source| source.id == entry.id),
                    "{model:?}: {}",
                    entry.id
                );
                assert_eq!(entry.image_size(), 0x800, "{model:?}: {}", entry.id);
                for part in entry.parts {
                    assert!(part.offset + part.length <= part.size, "{}", part.chip);
                    assert_eq!(part.sha1.len(), 40, "{}", part.chip);
                }
            }
        }
    }
}

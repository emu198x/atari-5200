//! Compare saved states from before and after POKEY 0.1.5.
//!
//! Two parts of a saved POKEY changed on the way from 0.1.2 to 0.1.5. 0.1.4
//! corrected the two short noise tables, which a save carries with it, and
//! 0.1.5 gave the paddle scan one counter in place of eight. [`split`] takes
//! both out, so that every other byte can still be compared.

/// The paddle inputs in a saved state.
#[derive(Debug, PartialEq, Eq)]
pub struct Pots {
    pub targets: [u8; 8],
    pub latches: [u8; 8],
    pub scanning: bool,
}

pub struct Split {
    /// The state without the paddle scan and the two short noise tables.
    pub rest: Vec<u8>,
    pub pots: Pots,
    /// Whether the noise tables are the ones from before 0.1.4.
    pub old_noise: bool,
}

/// A short noise table as POKEY built it before 0.1.4.
fn old_table(bits: u32, tap: u32) -> Vec<u8> {
    let period = (1_u32 << bits) - 1;
    let mut shift = period;
    (0..period)
        .map(|_| {
            let output = (shift & 1) as u8;
            let feedback = ((shift >> (bits - 1)) ^ (shift >> tap)) & 1;
            shift = (shift >> 1) | (feedback << (bits - 1));
            output
        })
        .collect()
}

/// Both tables as a save holds them, each after its length.
fn saved_tables(old: bool) -> Vec<u8> {
    let digits = |text: &str| text.bytes().map(|digit| digit - b'0').collect();
    let tables: [Vec<u8>; 2] = if old {
        [old_table(4, 2), old_table(5, 2)]
    } else {
        // Avery Lee, "Altirra Hardware Reference Manual", section 5.5.
        [
            digits("000011101100101"),
            digits("0000011100100010101111011010011"),
        ]
    };
    tables
        .iter()
        .flat_map(|table| std::iter::once(table.len() as u8).chain(table.iter().copied()))
        .collect()
}

pub fn split(state: &[u8]) -> Split {
    let find = |old| {
        let tables = saved_tables(old);
        let mut found = (0..state.len()).filter(|&at| state[at..].starts_with(&tables));
        let at = found.next()?;
        assert_eq!(found.next(), None, "one POKEY");
        Some((at, at + tables.len(), old))
    };
    let (tables, end, old_noise) = find(false)
        .or_else(|| find(true))
        .expect("the POKEY's noise tables");
    // A clock count of one to three bytes comes before the tables. All but its
    // last byte have the top bit set.
    let mut clock = tables - 1;
    while state[clock - 1] >= 0x80 {
        clock -= 1;
    }
    assert!(tables - clock <= 3, "a 16-bit clock count");
    let pots = clock - 25;
    let eight = |at: usize| std::array::from_fn(|pot| state[at + pot]);
    Split {
        rest: [&state[..pots], &state[end..]].concat(),
        pots: Pots {
            targets: eight(pots),
            latches: eight(pots + 8),
            scanning: state[clock - 1] != 0,
        },
        old_noise,
    }
}

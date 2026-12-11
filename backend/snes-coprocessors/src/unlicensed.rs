//! Unlicensed/bootleg coprocessors, mostly used for copy protection.
//!
//! Information used for implementation: <https://www.problemkaputt.de/fullsnes.htm#snescartunlicensedvariants>
//! Used by SNES games published by DVS Electronics (such as: Street Fighter EX Plus Alpha, King of
//! Fighters 98, etc.)

use bincode::{Decode, Encode};
use jgenesis_proc_macros::PartialClone;

/// Unknown bitswapping chip.
#[derive(Debug, Clone, Encode, Decode, PartialClone)]
pub struct UnkBitswap {
    latch: u8,
}

impl UnkBitswap {
    #[must_use]
    pub fn new() -> UnkBitswap {
        UnkBitswap { latch: 0 }
    }

    pub fn write(&mut self, byte: u8) {
        let mut value = byte;

        log::info!("Latch written: {byte:02X}");

        // Bitswap and unscramble the value.
        value = value.reverse_bits();
        value = ((value & 0b0111_1100) >> 2) | ((value & 0b11) << 5) | (value & 0b1000_0000);

        log::info!("Latch decoded: {value:02X}");
        self.latch = value;
    }

    #[must_use]
    pub fn read(&self) -> u8 {
        self.latch
    }
}

/// Unknown copy-protection chip for Tekken 2
#[derive(Debug, Clone, Encode, Decode, PartialClone)]
pub struct UnkTekken2 {
    // actually 4-bit
    value: u8,
    operation: u8,
    direction: u8,
}

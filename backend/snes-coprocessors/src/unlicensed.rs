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

        log::debug!("Latch written: {byte:02X}");

        // Bitswap and unscramble the value.
        value = value.reverse_bits();
        value = ((value & 0b0111_1100) >> 2) | ((value & 0b11) << 5) | (value & 0b1000_0000);

        log::debug!("Latch decoded: {value:02X}");
        self.latch = value;
    }

    #[must_use]
    pub fn read(&self) -> u8 {
        log::debug!("Latch read: {:02X}", self.latch);

        self.latch
    }
}

/// Unknown bank-switching chip, usually used in combination with the bitswapping chip.
/// TODO: This chip is undocumented and has only been reverse engineered from the ROM. (meaning
/// just guesswork here)
#[derive(Debug, Clone, Encode, Decode, PartialClone)]
pub struct UnkBankswitch {
    page: u8,
}

impl UnkBankswitch {
    #[must_use]
    pub fn new() -> UnkBankswitch {
        UnkBankswitch { page: 0 }
    }

    pub fn write(&mut self, byte: u8) {
        self.page = byte & 0x7F;
    }

    pub fn translate_bank(&mut self, bank: u8) -> u8 {
        bank.wrapping_add(self.page)
    }
}

/// Unknown ALU/shifting register-based chip.
#[derive(Debug, Clone, Encode, Decode, PartialClone)]
pub struct UnkCalculator {
    // actually 4-bit
    value: u8,
    operation: CalculatorOp,
    direction: bool,
}

#[derive(Debug, Clone, Encode, Decode, PartialClone)]
enum CalculatorOp {
    Arithmetic,
    Shift,
}

impl UnkCalculator {
    #[must_use]
    pub fn new() -> UnkCalculator {
        UnkCalculator { value: 0, operation: CalculatorOp::Arithmetic, direction: false }
    }

    fn process(&mut self, address: u16) -> Option<u8> {
        match (address >> 8) & 0b111 {
            0x00 => {
                self.value = 0;
                self.operation = CalculatorOp::Arithmetic;
                self.direction = false;

                None
            }
            0x01 => {
                // Process the operation
                let value = match self.operation {
                    CalculatorOp::Arithmetic => {
                        if self.direction {
                            // decrement
                            self.value - 1
                        } else {
                            // increment
                            self.value + 1
                        }
                    }
                    CalculatorOp::Shift => {
                        if self.direction {
                            // shift right
                            self.value >> 1
                        } else {
                            // shift left
                            self.value << 1
                        }
                    }
                };

                Some(value & 0xF)
            }
            0x02 => {
                self.value |= 0b1;
                None
            }
            0x03 => {
                self.value |= 0b10;
                None
            }
            0x04 => {
                self.value |= 0b100;
                None
            }
            0x05 => {
                self.value |= 0b1000;
                None
            }
            0x06 => {
                self.direction = true;
                None
            }
            0x07 => {
                self.operation = CalculatorOp::Shift;
                None
            }
            _ => {
                log::warn!("Unknown command sent to the mapper: [{address:02X}]");
                None
            }
        }
    }

    pub fn write(&mut self, address: u16, _value: u8) {
        // We don't care about the value.
        self.process(address);
    }

    pub fn read(&mut self, address: u16) -> Option<u8> {
        self.process(address)
    }
}

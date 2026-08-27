use crate::consts::{FONT_START_ADDRESS, FONTSET, RAM_SIZE, STACK_SIZE};

// Struct that symbolizes the memory components of a CHIP-8 system.
pub struct Memory {
    ram: [u8; RAM_SIZE],
    stack: [u16; STACK_SIZE],
    sp: usize,
}

impl Memory {
    /// Initializes a memory by setting the fonts between 0x050 - 0x1FF.
    pub fn new() -> Self {
        let mut memory = Memory {
            ram: [0; RAM_SIZE],
            stack: [0; STACK_SIZE],
            sp: 0,
        };

        memory.load_fontset();

        memory
    }
    /// Helper function to set digit fonts inside RAM.
    fn load_fontset(&mut self) {
        let start = FONT_START_ADDRESS;
        let end = start + FONTSET.len();

        self.ram[start..end].copy_from_slice(&FONTSET);
    }
    /// Loads ROM files into the RAM as binary, starting from the adress 0x200.
    pub fn load_rom(&mut self, rom_data: &[u8]) {
        let start = 0x200;
        let end = start + rom_data.len();
        self.ram[start..end].copy_from_slice(rom_data);
    }

    /// Push function to the stack.
    pub fn push(&mut self, data: u16) {
        if self.sp >= self.stack.len() {
            panic!("Stack Overflowed.")
        }

        self.sp += 1;
        self.stack[self.sp] = data;
    }
    /// Pop function to the stack.
    pub fn pop(&mut self) -> u16 {
        if self.sp <= 0 {
            panic!("Stack Underflowed.")
        }

        self.sp -= 1;

        self.stack[self.sp + 1]
    }
}

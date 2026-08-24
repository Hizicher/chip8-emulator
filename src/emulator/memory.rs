use crate::consts::{RAM_SIZE,STACK_SIZE};

// Struct that symbolizes the memory components of a CHIP-8 system.
pub struct Memory {
    ram: [u8; RAM_SIZE],
    stack: [u16; STACK_SIZE],
    pub sp: usize,
}

impl Memory {

    pub fn push(&mut self, data: u16) {

        if self.sp >= self.stack.len() {
            panic!("Stack Overflowed.")
        }

        self.sp += 1;
        self.stack[self.sp] = data;
    }

    pub fn pop(&mut self) -> u16 {

        if self.sp <= 0 {
            panic!("Stack Underflowed.")
        }
        
        self.sp -= 1;

        self.stack[self.sp + 1]
    }

}

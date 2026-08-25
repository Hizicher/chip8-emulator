mod cpu;
mod display;
mod memory;
mod timers;

use cpu::CPU;
use display::Display;
use memory::Memory;
use timers::Timers;

/// Represents the CHIP-8 emulator by connecting all the hardware representing structs to each other.
pub struct Chip8 {
    cpu: CPU,
    memory: Memory,
    display: Display,
    timers: Timers,
}

impl Chip8 {
    pub fn new() -> Self {
        Chip8 {
            cpu: CPU::new(),
            memory: Memory::new(),
            display: Display::new(),
            timers: Timers::new(),
        }
    }
}

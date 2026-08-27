mod cpu;
mod display;
mod memory;
mod timers;

use cpu::CPU;
use display::Display;
use memory::Memory;
use timers::Timers;

use std::thread;
use std::time::{Duration, Instant};

use crate::consts::INSTRUCTION_READING_FREQUENCY;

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

    /// Runs the instruction reading loop.
    /// Necessary for hindering the instructions to be read too quick for the user.
    pub fn run(&mut self) {
        // Target frequency rate for how quick the instructions are going to be read.
        let target_frequency = Duration::from_secs_f64(1.0 / INSTRUCTION_READING_FREQUENCY);

        loop {
            // Start time for the instruction reading.
            let instruction_start = Instant::now();

            // fetching/decoding/execution will be here.

            // How much time passed since the instruction in question is read.
            let elapsed_time = instruction_start.elapsed();

            // If the passed time is less than the target rate we sleep the loop for a while in order to slow the instruction reading.
            if elapsed_time < target_frequency {
                thread::sleep(target_frequency - elapsed_time);
            }
        }
    }
}

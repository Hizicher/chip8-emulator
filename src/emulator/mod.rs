mod timers;
mod cpu;
mod memory;
mod display;

use crate::consts::ALL_FONTS;
use timers::Timers;
use cpu::CPU;
use memory::Memory;
use display::Display;

pub struct Emulator {
    cpu: CPU,
    memory: Memory,
    display: Display,
    timers: Timers,
}


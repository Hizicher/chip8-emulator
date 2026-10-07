mod cpu;
mod display;
mod memory;
mod timers;

use cpu::CPU;
use display::Display;
use memory::Memory;
use timers::Timers;

use std::fs;
use std::thread;
use std::time::{Duration, Instant};

use crate::consts::{INSTRUCTION_READING_FREQUENCY, MAIN_LOOP_SLEEP_TIME, TIMER_DECREASE_RATE};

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
    /// Sets the values in Chip8 components to where they initially were when [`Chip8`] was initialized by the [`new()`] method.
    pub fn reset(&mut self) {
        self.cpu = CPU::new();
        self.memory = Memory::new();
        self.display = Display::new();
        self.timers = Timers::new();
    }

    /// Loads ROM files into the memory starting from the adress 0x200.
    pub fn load_rom(&mut self, path: &str) {
        let rom_data: Vec<u8> = fs::read(path).expect("ROM file was unable to be read.");
        // When a new ROM loads Chip8 resests the memory and its other values.
        self.reset();
        // Loading bytes to the RAM.
        let start = 0x200;
        let end = start + rom_data.len();
        self.memory.ram[start..end].copy_from_slice(&rom_data);
    }

    /// Runs the instruction reading loop.
    /// Necessary for hindering the instructions to be read too quick for the user.
    pub fn run(&mut self) {
        // Target frequency rate for how quick the instructions are going to be read.
        let cpu_frequency = Duration::from_secs_f64(1.0 / INSTRUCTION_READING_FREQUENCY);

        // Target frequency for updating timers.
        let timer_frequency = Duration::from_secs_f64(1.0 / TIMER_DECREASE_RATE);

        // Accumulate times for both operations.
        let mut cpu_accumulator = Duration::ZERO;
        let mut timer_accumulator = Duration::ZERO;

        let mut last_frame = Instant::now();

        loop {
            let now = Instant::now();
            let delta = now.duration_since(last_frame);
            last_frame = now;

            cpu_accumulator += delta;
            timer_accumulator += delta;
            // As accumulators have waited for a while, the operations execute in the necessary amount of times to catch the targeted frequency.
            while cpu_accumulator >= cpu_frequency {
                // fetching/decoding/execution will be here.
                cpu_accumulator -= cpu_frequency;
            }

            while timer_accumulator >= timer_frequency {
                self.timers.decrease_timers();
                timer_accumulator -= timer_frequency;
            }
            // Sleeps this code block to not to block the computer's CPU unnecessarily when there is no operation to do.
            thread::sleep(Duration::from_micros(MAIN_LOOP_SLEEP_TIME));
        }
    }
    /// Fetches the current 16-bit instruction that PC is pointing to.
    fn fetch(&mut self) -> u16 {
        let first_byte: u16 = self.memory.ram[self.cpu.pc as usize] as u16;
        let second_byte: u16 = self.memory.ram[self.cpu.pc as usize] as u16;
        // An instruction consists of 2 bytes next to each other in the memory.
        // Each index in our RAM is 8-bits. In order to get the full instruction we have to do logical left bit sift at the first index.
        let instruction = (first_byte << 8) + second_byte;
        // TODO: Add upper boundary for PC.
        self.cpu.pc += 2;

        instruction
    }

    fn decode_and_execute(&mut self, opcode: u16) {
        // The first nibble (a.k.a 4-bit) that defines the type of opcode.
        let kind = opcode & 0xF000;
        // The second nibble that is used for looking up values on registers V0-VF.
        let x = (opcode & 0x0F00) as usize;
        // The third nibble, also is used for looking up values on registers V0-VF.
        let y = (opcode & 0x00F0) as usize;
        // The fourth nibble, just a 4-bit number.
        let n = opcode & 0x000F;
        // The second byte, an immediate number.
        let nn = (opcode & 0x00FF) as u8;
        // The last three nibbles that symbolize a memory address.
        let nnn = opcode & 0x0FFF;

        match (kind, x, y, n) {
            // Clear display.
            (0x0, 0x0, 0xE, 0x0) => self.display.clear(),
            // Return from a subroutine and set the PC to the value on top of the stack.
            (0x0, 0x0, 0xE, 0xE) => self.cpu.pc = self.memory.pop(),
            // Jump unconditionally to NNN.
            (0x1, _, _, _) => self.cpu.pc = nnn,
            // Jump to NNN and push PC to the stack to return back.
            (0x2, _, _, _) => {
                self.memory.push(self.cpu.pc as u16);
                self.cpu.pc = nnn;
            }
            // Skip one instruction (2 bytes) if VX is equal to NN.
            (0x3, _, _, _) => {
                if self.cpu.v[x] == nn {
                    self.cpu.pc += 2
                }
            }
            // Skip one instruction (2 bytes) if VX is NOT equal to NN.
            (0x4, _, _, _) => {
                if self.cpu.v[x] != nn {
                    self.cpu.pc += 2
                }
            }
            // Skip one instruction (2 bytes) if VX is equal to VY.
            (0x5, _, _, 0x0) => {
                if self.cpu.v[x] == self.cpu.v[y] {
                    self.cpu.pc += 2
                }
            }
            // Skip one instruction (2 bytes) if VX is NOT equal to VY.
            (0x9, _, _, 0x0) => {
                if self.cpu.v[x] != self.cpu.v[y] {
                    self.cpu.pc += 2
                }
            }
            // Sets VX to NN.
            (0x6, _, _, _) => self.cpu.v[x] = nn,
            // Adds the value NN to VX.
            (0x7, _, _, _) => self.cpu.v[x] += nn,
            // Sets VX to VY's value.
            (0x8, _, _, 0x0) => self.cpu.v[x] = self.cpu.v[y],
            // Sets VX to bitwise OR value of VX and VY.
            (0x8, _, _, 0x1) => self.cpu.v[x] = self.cpu.v[x] | self.cpu.v[y],
            // Sets VX to bitwise AND value of VX and VY.
            (0x8, _, _, 0x2) => self.cpu.v[x] = self.cpu.v[x] & self.cpu.v[y],
            // Sets VX to bitwise XOR value of VX and VY.
            (0x8, _, _, 0x3) => self.cpu.v[x] = self.cpu.v[x] ^ self.cpu.v[y],
            // Sets VX to VX + VY, however, if the result overflows 8 bits the flag register is set to 1.
            (0x8, _, _, 0x4) => {
                let added_value = self.cpu.v[x] + self.cpu.v[y];
                if !(added_value > self.cpu.v[x] && added_value > self.cpu.v[y]) {
                    self.cpu.v[0xF] = 1;
                }
                self.cpu.v[x] = added_value;
            }
            // Sets VX to VX - VY and sets the VF to 0 or 1 depending on if the result not underflows or not.
            (0x8, _, _, 0x5) => {
                self.cpu.v[x] -= self.cpu.v[y];
                if self.cpu.v[x] >= self.cpu.v[y] {
                    self.cpu.v[0xF] = 1;
                } else {
                    self.cpu.v[0xF] = 0;
                }
            }
            // Sets VX to VY's value.
            (0x8, _, _, 0x6) => self.cpu.v[x] = self.cpu.v[y],
            // Sets VX to VY - VX and sets the VF to 0 or 1 depending on if the result not underflows or not.
            (0x8, _, _, 0x7) => {
                self.cpu.v[x] = self.cpu.v[y] - self.cpu.v[x];
                if self.cpu.v[y] >= self.cpu.v[x] {
                    self.cpu.v[0xF] = 1;
                } else {
                    self.cpu.v[0xF] = 0;
                }
            }
            // Sets VX to VY's value.
            (0x8, _, _, 0xE) => self.cpu.v[x] = self.cpu.v[y],
            // Sets VX to VY's value.
            (0x8, _, _, 0x5) => self.cpu.v[x] = self.cpu.v[y],
        }
    }
}

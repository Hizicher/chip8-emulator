use crate::consts::{DISPLAY_HEIGHT, DISPLAY_WIDTH};

/// Struct that symbolizes a CHIP-8 system display by including a 1D array of 64 * 32 pixels as an instance to represent a monochrome screen.
pub struct Display {
    pixels: [bool; DISPLAY_WIDTH * DISPLAY_HEIGHT],
}

impl Display {
    pub fn new() -> Self {
        Display {
            pixels: [false; DISPLAY_WIDTH * DISPLAY_HEIGHT],
        }
    }
    pub fn clear(&mut self) {
        self.pixels = [false; DISPLAY_WIDTH * DISPLAY_HEIGHT];
    }
}

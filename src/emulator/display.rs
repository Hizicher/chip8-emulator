use crate::consts::{DISPLAY_WIDTH, DISPLAY_HEIGHT};

/// Struct that symbolizes a CHIP-8 system display by including an array of 64 * 32 pixels as an instance.
pub struct Display {
    pixels: [bool; DISPLAY_WIDTH * DISPLAY_HEIGHT],
}
/// Struct that symbolizes a CHIP-8 system display by including an array of 64 * 32 pixels as an instance.
pub struct Display {
    pixels: [bool; 64 * 32],
}
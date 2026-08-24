pub const RAM_SIZE: usize = 4096;

pub const STACK_SIZE: usize = 16;

pub const DISPLAY_WIDTH: usize = 64;

pub const DISPLAY_HEIGHT: usize = 32;

// Formatted by ChatGPT 5.6 Luna
const ZERO_FONT: [u8; 5] = [
    0xF0,
    0x90,
    0x90,
    0x90,
    0xF0,
];

const ONE_FONT: [u8; 5] = [
    0x20,
    0x60,
    0x20,
    0x20,
    0x70,
];

const TWO_FONT: [u8; 5] = [
    0xF0,
    0x10,
    0xF0,
    0x80,
    0xF0,
];

const THREE_FONT: [u8; 5] = [
    0xF0,
    0x10,
    0xF0,
    0x10,
    0xF0,
];

const FOUR_FONT: [u8; 5] = [
    0x90,
    0x90,
    0xF0,
    0x10,
    0x10,
];

const FIVE_FONT: [u8; 5] = [
    0xF0,
    0x80,
    0xF0,
    0x10,
    0xF0,
];

const SIX_FONT: [u8; 5] = [
    0xF0,
    0x80,
    0xF0,
    0x90,
    0xF0,
];

const SEVEN_FONT: [u8; 5] = [
    0xF0,
    0x10,
    0x20,
    0x40,
    0x40,
];

const EIGHT_FONT: [u8; 5] = [
    0xF0,
    0x90,
    0xF0,
    0x90,
    0xF0,
];

const NINE_FONT: [u8; 5] = [
    0xF0,
    0x90,
    0xF0,
    0x10,
    0xF0,
];

const A_FONT: [u8; 5] = [
    0xF0,
    0x90,
    0xF0,
    0x90,
    0x90,
];

const B_FONT: [u8; 5] = [
    0xE0,
    0x90,
    0xE0,
    0x90,
    0xE0,
];

const C_FONT: [u8; 5] = [
    0xF0,
    0x80,
    0x80,
    0x80,
    0xF0,
];

const D_FONT: [u8; 5] = [
    0xE0,
    0x90,
    0x90,
    0x90,
    0xE0,
];

const E_FONT: [u8; 5] = [
    0xF0,
    0x80,
    0xF0,
    0x80,
    0xF0,
];

const F_FONT: [u8; 5] = [
    0xF0,
    0x80,
    0xF0,
    0x80,
    0x80,
];

pub const ALL_FONTS: [[u8; 5]; 16] = [
    ZERO_FONT,
    ONE_FONT,
    TWO_FONT,
    THREE_FONT,
    FOUR_FONT,
    FIVE_FONT,
    SIX_FONT,
    SEVEN_FONT,
    EIGHT_FONT,
    NINE_FONT,
    A_FONT,
    B_FONT,
    C_FONT,
    D_FONT,
    E_FONT,
    F_FONT,
];
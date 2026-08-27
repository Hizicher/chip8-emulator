/// Struct that symbolizes a CHIP-8 central procesing unit.
pub struct CPU {
    /// Program Counter to point at the current memory instruction.
    pub(crate) pc: usize,
    /// Register I for pointing at the memory locations.
    pub(crate) i: u16,
    /// An array of 8-bit variable registers that holds V0 to VF in the respective index order.
    pub(crate) variable_registers: [u8; 16],
}

impl CPU {
    /// Initializes a CPU with the default start up values.
    pub fn new() -> Self {
        CPU {
            pc: 0x200,
            i: 0,
            variable_registers: [0; 16],
        }
    }
}

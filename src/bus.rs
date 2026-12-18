/// Bus as seen by the SM83: the common [`cpu_bus::Bus8`] memory bus, plus
/// the interrupt registers.
///
/// Time is counted in M-cycles (4 clock cycles). Each `read` or `write` is
/// exactly one M-cycle, and the CPU calls `tick(1)` for every internal
/// M-cycle with no access. A machine that needs cycle accuracy advances the
/// PPU, timers and DMA inside these three methods.
pub trait Bus: cpu_bus::Bus8 {
    /// Pending and enabled interrupts (`IE & IF`, low 5 bits:
    /// VBlank, LCD STAT, Timer, Serial, Joypad). Default: none.
    fn pending_interrupts(&mut self) -> u8 {
        0
    }

    /// Clears bit `bit` of IF when the CPU services that interrupt.
    fn acknowledge_interrupt(&mut self, _bit: u8) {}
}

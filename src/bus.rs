/// Memory bus and interrupt lines as seen by the SM83.
///
/// Time is counted in M-cycles (4 clock cycles). Each [`Bus::read`] or
/// [`Bus::write`] is exactly one M-cycle, and the CPU calls [`Bus::idle`]
/// for every internal M-cycle with no access. A machine that needs cycle
/// accuracy advances the PPU, timers and DMA inside these three methods.
pub trait Bus {
    /// Reads one byte. Consumes one M-cycle.
    fn read(&mut self, addr: u16) -> u8;

    /// Writes one byte. Consumes one M-cycle.
    fn write(&mut self, addr: u16, value: u8);

    /// Internal M-cycle with no bus access. Default: does nothing.
    fn idle(&mut self) {}

    /// Pending and enabled interrupts (`IE & IF`, low 5 bits:
    /// VBlank, LCD STAT, Timer, Serial, Joypad). Default: none.
    fn pending_interrupts(&mut self) -> u8 {
        0
    }

    /// Clears bit `bit` of IF when the CPU services that interrupt.
    fn acknowledge_interrupt(&mut self, _bit: u8) {}
}

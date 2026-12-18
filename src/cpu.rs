use crate::Bus;

/// Flag register (F) bits. The low nibble always reads 0.
pub mod flags {
    pub const C: u8 = 1 << 4;
    pub const H: u8 = 1 << 5;
    pub const N: u8 = 1 << 6;
    pub const Z: u8 = 1 << 7;
}

/// Programmer-visible registers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Registers {
    pub a: u8,
    pub f: u8,
    pub b: u8,
    pub c: u8,
    pub d: u8,
    pub e: u8,
    pub h: u8,
    pub l: u8,
    pub sp: u16,
    pub pc: u16,
}

/// SM83 core.
#[derive(Debug, Clone, Default)]
pub struct Cpu {
    pub regs: Registers,
    /// Interrupt master enable.
    pub ime: bool,
    pub halted: bool,
    m_cycles: u64,
    /// Set by EI: IME becomes true after the next instruction.
    ime_scheduled: bool,
}

impl Cpu {
    pub fn new() -> Self {
        Self::default()
    }

    /// Hardware reset: PC at 0x0000 (boot ROM entry), IME off. Register
    /// values after the boot ROM are left to the machine.
    pub fn reset(&mut self) {
        self.regs = Registers::default();
        self.ime = false;
        self.ime_scheduled = false;
        self.halted = false;
    }

    /// Total M-cycles executed since creation.
    pub fn m_cycles(&self) -> u64 {
        self.m_cycles
    }

    /// Executes one instruction (or one interrupt dispatch) and returns the
    /// number of M-cycles consumed.
    pub fn step(&mut self, bus: &mut impl Bus) -> u32 {
        let start = self.m_cycles;
        let enable_ime = core::mem::take(&mut self.ime_scheduled);
        let pending = bus.pending_interrupts() & 0x1F;

        if self.halted {
            if pending == 0 {
                self.idle(bus);
                return (self.m_cycles - start) as u32;
            }
            // TODO: HALT bug when IME is off and an interrupt is pending.
            self.halted = false;
        }

        if self.ime && pending != 0 {
            self.dispatch_interrupt(bus, pending);
        } else {
            let opcode = self.fetch(bus);
            self.execute(bus, opcode);
        }
        if enable_ime {
            self.ime = true;
        }
        (self.m_cycles - start) as u32
    }

    fn execute(&mut self, bus: &mut impl Bus, opcode: u8) {
        match opcode {
            // NOP
            0x00 => {}
            // LD A,n
            0x3E => self.regs.a = self.fetch(bus),
            // HALT
            0x76 => self.halted = true,
            // DI
            0xF3 => {
                self.ime = false;
                self.ime_scheduled = false;
            }
            // EI
            0xFB => self.ime_scheduled = true,
            // TODO: STOP (0x10), CB prefix, the rest of the table.
            _ => unimplemented!(
                "SM83 opcode {opcode:#04x} at {:#06x}",
                self.regs.pc.wrapping_sub(1)
            ),
        }
    }

    /// 5 M-cycles: two idle, push PC, jump to 0x40 + 8 * bit.
    fn dispatch_interrupt(&mut self, bus: &mut impl Bus, pending: u8) {
        let bit = pending.trailing_zeros() as u8;
        self.ime = false;
        self.idle(bus);
        self.idle(bus);
        self.push(bus, self.regs.pc);
        bus.acknowledge_interrupt(bit);
        self.regs.pc = 0x0040 + 8 * u16::from(bit);
        self.idle(bus);
    }

    fn read(&mut self, bus: &mut impl Bus, addr: u16) -> u8 {
        self.m_cycles += 1;
        bus.read(addr)
    }

    fn write(&mut self, bus: &mut impl Bus, addr: u16, value: u8) {
        self.m_cycles += 1;
        bus.write(addr, value);
    }

    fn idle(&mut self, bus: &mut impl Bus) {
        self.m_cycles += 1;
        bus.tick(1);
    }

    fn fetch(&mut self, bus: &mut impl Bus) -> u8 {
        let value = self.read(bus, self.regs.pc);
        self.regs.pc = self.regs.pc.wrapping_add(1);
        value
    }

    fn push(&mut self, bus: &mut impl Bus, value: u16) {
        let [hi, lo] = value.to_be_bytes();
        self.regs.sp = self.regs.sp.wrapping_sub(1);
        self.write(bus, self.regs.sp, hi);
        self.regs.sp = self.regs.sp.wrapping_sub(1);
        self.write(bus, self.regs.sp, lo);
    }
}

impl<B: Bus> cpu_bus::Cpu<B> for Cpu {
    fn reset(&mut self, _bus: &mut B) {
        Cpu::reset(self);
    }

    fn step(&mut self, bus: &mut B) -> u32 {
        Cpu::step(self, bus)
    }

    fn cycles(&self) -> u64 {
        self.m_cycles
    }
}

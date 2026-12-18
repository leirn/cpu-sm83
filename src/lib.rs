//! Sharp SM83 CPU core (the Game Boy CPU, inside the LR35902 SoC).
//!
//! Not a Z80: no IX/IY, no shadow registers, no ED/DD/FD prefixes, different
//! flags, and a few instructions of its own (LDH, SWAP, STOP...).
//!
//! The core knows nothing about the memory map: the host machine implements
//! [`Bus`] and drives the CPU with [`Cpu::step`].
#![no_std]
#![forbid(unsafe_code)]

mod bus;
mod cpu;

pub use bus::Bus;
pub use cpu::{Cpu, Registers, flags};
pub use cpu_bus;

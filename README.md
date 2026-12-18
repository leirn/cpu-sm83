# cpu-sm83

Bus-agnostic Sharp SM83 CPU core in Rust (`no_std`), built on
[cpu-bus](https://github.com/leirn/cpu-bus): the Game Boy and Game
Boy Color CPU, inside the LR35902 SoC.

It is kept separate from `cpu-z80` on purpose: the SM83 has no IX/IY, no
shadow registers, no ED/DD/FD prefixes, different flags, and instructions
of its own (LDH, SWAP, STOP...).

## Usage

The machine implements `cpu_bus::Bus8` and `cpu_sm83::Bus`. Each
`read`/`write` is one M-cycle and `tick(1)` is called for internal M-cycles,
so the PPU, timers and DMA can be advanced there. Interrupts go through
`pending_interrupts` (IE & IF) and `acknowledge_interrupt`.

```rust
use cpu_sm83::cpu_bus::Bus8;
use cpu_sm83::{Bus, Cpu};

struct GameBoy { ram: [u8; 0x10000] }

impl Bus8 for GameBoy {
    fn read(&mut self, addr: u16) -> u8 { self.ram[addr as usize] }
    fn write(&mut self, addr: u16, value: u8) { self.ram[addr as usize] = value; }
}

impl Bus for GameBoy {}

let mut gb = GameBoy { ram: [0; 0x10000] };
let mut cpu = Cpu::new();
let m_cycles = cpu.step(&mut gb);
```

## Tests

Per-instruction tests come from
[SingleStepTests/sm83](https://github.com/SingleStepTests/sm83):

```sh
SST_DIR=path/to/sm83/v1 cargo test -- --ignored --nocapture
```

## Status

Skeleton: interrupt dispatch, HALT, delayed EI, and the `NOP`, `LD A,n`,
`HALT`, `DI`, `EI` opcodes. Still to do: the rest of the table, the CB
prefix, STOP and the HALT bug.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.

Unless you explicitly state otherwise, any contribution intentionally
submitted for inclusion in the work by you, as defined in the Apache-2.0
license, shall be dual licensed as above, without any additional terms or
conditions.

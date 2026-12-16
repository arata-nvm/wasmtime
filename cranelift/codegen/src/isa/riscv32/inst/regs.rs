//! Riscv32 ISA definitions: registers.

use crate::machinst::Reg;

use regalloc2::{PReg, RegClass};

#[inline]
pub const fn zero_reg() -> Reg {
    x_reg(0)
}

#[inline]
pub const fn link_reg() -> Reg {
    x_reg(1)
}

#[inline]
pub const fn stack_reg() -> Reg {
    x_reg(2)
}

#[inline]
pub const fn fp_reg() -> Reg {
    x_reg(8)
}

#[inline]
pub const fn px_reg(enc: usize) -> PReg {
    PReg::new(enc, RegClass::Int)
}

#[inline]
pub const fn x_reg(enc: usize) -> Reg {
    Reg::from_real_reg(px_reg(enc))
}

use regalloc2::{MachineEnv, PRegSet};

use crate::isa::riscv32::inst::regs::px_reg;

/// `t1`-`t2`, `a0`-`a7`, and `t3`-`t6`
const CALLER_SAVED_INT_REGS: PRegSet = PRegSet::empty()
    .with(px_reg(6))
    .with(px_reg(7))
    .with(px_reg(10))
    .with(px_reg(11))
    .with(px_reg(12))
    .with(px_reg(13))
    .with(px_reg(14))
    .with(px_reg(15))
    .with(px_reg(16))
    .with(px_reg(17))
    .with(px_reg(28))
    .with(px_reg(29))
    .with(px_reg(30))
    .with(px_reg(31));

const fn create_machine_env() -> MachineEnv {
    MachineEnv {
        preferred_regs_by_class: [CALLER_SAVED_INT_REGS, PRegSet::empty(), PRegSet::empty()],
        non_preferred_regs_by_class: [PRegSet::empty(), PRegSet::empty(), PRegSet::empty()],
        scratch_by_class: [None, None, None],
        fixed_stack_slots: vec![],
    }
}

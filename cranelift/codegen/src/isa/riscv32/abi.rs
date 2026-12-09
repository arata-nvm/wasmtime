use regalloc2::{MachineEnv, PRegSet};

use crate::isa::riscv32::inst::regs::px_reg;

const CALLER_SAVED_INT_REGS: [usize; 14] = [
    6, 7, // t1-t2
    10, 11, 12, 13, 14, 15, 16, 17, // a0-a7
    28, 29, 30, 31, // t3-t6
];

const fn create_reg_environment() -> MachineEnv {
    let preferred_int_regs = {
        let mut set = PRegSet::empty();
        let mut i = 0;
        while i < CALLER_SAVED_INT_REGS.len() {
            set.add(px_reg(CALLER_SAVED_INT_REGS[i]));
            i += 1;
        }
        set
    };

    MachineEnv {
        preferred_regs_by_class: [preferred_int_regs, PRegSet::empty(), PRegSet::empty()],
        non_preferred_regs_by_class: [PRegSet::empty(), PRegSet::empty(), PRegSet::empty()],
        scratch_by_class: [None, None, None],
        fixed_stack_slots: vec![],
    }
}

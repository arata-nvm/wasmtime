use crate::{
    ir::Inst,
    isa::riscv32::{Riscv32Backend, inst::MInst},
    machinst::{InstOutput, Lower, LowerBackend, MachLabel},
};

pub(crate) mod isle;

impl LowerBackend for Riscv32Backend {
    type MInst = MInst;

    fn lower(&self, ctx: &mut Lower<Self::MInst>, inst: Inst) -> Option<InstOutput> {
        isle::lower(ctx, self, inst)
    }

    fn lower_branch(
        &self,
        ctx: &mut Lower<Self::MInst>,
        inst: Inst,
        targets: &[MachLabel],
    ) -> Option<()> {
        isle::lower_branch(ctx, self, inst, targets)
    }
}

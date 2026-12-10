use crate::{
    ir::{Inst as IRInst, Opcode},
    isa::riscv32::{Riscv32Backend, inst::Inst},
    machinst::{InstOutput, Lower, LowerBackend, MachLabel},
};

impl LowerBackend for Riscv32Backend {
    type MInst = Inst;

    fn lower(&self, ctx: &mut Lower<Self::MInst>, inst: IRInst) -> Option<InstOutput> {
        match ctx.data(inst).opcode() {
            Opcode::Return => {
                assert_eq!(ctx.num_inputs(inst), 0);
                ctx.gen_return(&[]);
                Some(InstOutput::new())
            }
            _ => todo!(),
        }
    }

    fn lower_branch(
        &self,
        _ctx: &mut Lower<Self::MInst>,
        _inst: IRInst,
        _targets: &[MachLabel],
    ) -> Option<()> {
        todo!()
    }
}

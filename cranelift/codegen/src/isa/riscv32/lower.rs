use crate::{
    ir::{Inst as IRInst, Opcode, types::I32},
    isa::riscv32::{
        Riscv32Backend,
        inst::{AluOpRRI, Inst, zero_reg},
    },
    machinst::{InstOutput, Lower, LowerBackend, MachLabel, ValueRegs},
};
use smallvec::smallvec;

impl LowerBackend for Riscv32Backend {
    type MInst = Inst;

    fn lower(&self, ctx: &mut Lower<Self::MInst>, inst: IRInst) -> Option<InstOutput> {
        match ctx.data(inst).opcode() {
            Opcode::Iconst => {
                let imm = ctx.get_constant(inst).unwrap() as u32 as i32;
                assert!(-2048 <= imm && imm <= 2047);
                let rd = ctx.alloc_tmp(I32).only_reg().unwrap();
                ctx.emit(Inst::AluRRI {
                    op: AluOpRRI::Addi,
                    rd,
                    rs: zero_reg(),
                    imm,
                });
                Some(smallvec![ValueRegs::one(rd.to_reg())])
            }
            Opcode::Return => {
                let mut rets = vec![];
                for i in 0..ctx.num_inputs(inst) {
                    let input = ctx.input_as_value(inst, i);
                    rets.push(ctx.put_value_in_regs(input));
                }
                ctx.gen_return(&rets);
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

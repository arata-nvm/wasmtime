//! ISLE integration glue code for riscv32 lowering.

// Pull in the ISLE generated code.
pub mod generated_code;
use generated_code::MInst;

// Types that the generated ISLE code uses via `use super::*`.
use crate::{
    ir::{
        BlockCall, DataFlowGraph, ExternalName, Inst, InstructionData, MemFlagsData, Opcode,
        StackSlot, TrapCode, Value, ValueList, condcodes::*, immediates::*, types::*,
    },
    isa::riscv32::{Riscv32Backend, inst::*},
    machinst::{
        ArgPair, CallArgList, CallInfo, CallRetList, InstOutput, MachInst, VCodeConstant,
        VCodeConstantData, isle::*,
    },
};
use alloc::boxed::Box;
use alloc::vec::Vec;
use regalloc2::PReg;

type VecArgPair = Vec<ArgPair>;
type BoxCallInfo = Box<CallInfo<ExternalName>>;

pub(crate) struct RV32IsleContext<'a, 'b, I, B>
where
    I: VCodeInst,
    B: LowerBackend,
{
    pub lower_ctx: &'a mut Lower<'b, I>,
    pub backend: &'a B,
}

impl generated_code::Context for RV32IsleContext<'_, '_, MInst, Riscv32Backend> {
    isle_lower_prelude_methods!();

    fn emit(&mut self, inst: &MInst) -> Unit {
        self.lower_ctx.emit(inst.clone());
    }

    fn gen_call_info(
        &mut self,
        sig: Sig,
        dest: ExternalName,
        uses: CallArgList,
        defs: CallRetList,
        try_call_info: Option<TryCallInfo>,
        patchable: bool,
    ) -> BoxCallInfo {
        let sig_data = &self.lower_ctx.sigs()[sig];
        let stack_ret_space = sig_data.sized_stack_ret_space();
        let stack_arg_space = sig_data.sized_stack_arg_space();
        self.lower_ctx
            .abi_mut()
            .accumulate_outgoing_args_size(stack_ret_space + stack_arg_space);

        Box::new(
            self.lower_ctx
                .gen_call_info(sig, dest, uses, defs, try_call_info, patchable),
        )
    }

    fn gen_stack_addr(&mut self, slot: StackSlot, offset: Offset32) -> Reg {
        let rd = self.temp_writable_reg(I32);
        let inst = self
            .lower_ctx
            .abi()
            .sized_stackslot_addr(slot, i32::from(offset), rd);
        self.emit(&inst);
        rd.to_reg()
    }

    fn zero_reg(&mut self) -> Reg {
        zero_reg()
    }

    fn imm64_to_i32(&mut self, imm: Imm64) -> i32 {
        imm.bits() as i32
    }

    fn const_hi20(&mut self, c: i32) -> i32 {
        c.wrapping_add(0x800) >> 12
    }

    fn const_lo12(&mut self, c: i32) -> i32 {
        (c << 20) >> 20
    }

    fn i32_to_simm12(&mut self, imm: i32) -> Option<i32> {
        (-2048..=2047).contains(&imm).then_some(imm)
    }
}

impl RV32IsleContext<'_, '_, MInst, Riscv32Backend> {
    fn dfg(&self) -> &DataFlowGraph {
        &self.lower_ctx.f.dfg
    }
}

pub(crate) fn lower(
    lower_ctx: &mut Lower<MInst>,
    backend: &Riscv32Backend,
    inst: Inst,
) -> Option<InstOutput> {
    let mut ctx = RV32IsleContext { lower_ctx, backend };
    generated_code::constructor_lower(&mut ctx, inst)
}
pub(crate) fn lower_branch(
    lower_ctx: &mut Lower<MInst>,
    backend: &Riscv32Backend,
    inst: Inst,
    targets: &MachLabelSlice,
) -> Option<()> {
    let mut ctx = RV32IsleContext { lower_ctx, backend };
    generated_code::constructor_lower_branch(&mut ctx, inst, targets)
}

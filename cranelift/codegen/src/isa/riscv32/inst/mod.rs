use crate::{
    CodegenResult,
    binemit::{Addend, CodeOffset, Reloc},
    ir::{Type, types::I32},
    isa::{FunctionAlignment, riscv32::abi::Riscv32MachineDeps},
    machinst::*,
};
use alloc::vec::Vec;

pub mod emit;
pub use self::emit::*;
pub mod regs;
pub use self::regs::*;

type VecArgPair = Vec<ArgPair>;
type VecRetPair = Vec<RetPair>;

#[derive(Clone, Debug)]
pub enum Inst {
    Args {
        args: VecArgPair,
    },
    Rets {
        rets: VecRetPair,
    },
    Ret,
    AluRRI {
        op: AluOpRRI,
        rd: Writable<Reg>,
        rs: Reg,
        imm: i32,
    },
}

#[derive(Clone, Debug)]
pub enum AluOpRRI {
    Addi,
}

impl MachInst for Inst {
    type LabelUse = LabelUse;
    type ABIMachineSpec = Riscv32MachineDeps;

    const TRAP_OPCODE: &'static [u8] = &[0; 4];

    fn get_operands(&mut self, collector: &mut impl OperandVisitor) {
        match self {
            Self::Rets { rets } => {
                for RetPair { vreg, preg } in rets {
                    collector.reg_fixed_use(vreg, *preg);
                }
            }
            Self::AluRRI { rd, rs, .. } => {
                collector.reg_def(rd);
                collector.reg_use(rs);
            }
            _ => todo!(),
        }
    }

    fn is_move(&self) -> Option<(Writable<Reg>, Reg)> {
        match self {
            Self::Args { .. } | Self::Rets { .. } | Self::Ret | Self::AluRRI { .. } => None,
        }
    }

    fn is_term(&self) -> MachTerminator {
        match self {
            Self::Args { .. } | Self::AluRRI { .. } => MachTerminator::None,
            Self::Rets { .. } | Self::Ret => MachTerminator::Ret,
        }
    }

    fn is_trap(&self) -> bool {
        match self {
            Self::Args { .. } | Self::Rets { .. } | Self::Ret | Self::AluRRI { .. } => false,
        }
    }

    fn is_args(&self) -> bool {
        todo!()
    }

    fn call_type(&self) -> CallType {
        match self {
            Self::Args { .. } | Self::Rets { .. } | Self::Ret | Self::AluRRI { .. } => {
                CallType::None
            }
        }
    }

    fn is_included_in_clobbers(&self) -> bool {
        match self {
            Inst::Args { .. } => false,
            _ => true,
        }
    }

    fn is_mem_access(&self) -> bool {
        todo!()
    }

    fn gen_move(_to_reg: Writable<Reg>, _from_reg: Reg, _ty: Type) -> Self {
        todo!()
    }

    fn gen_dummy_use(_reg: Reg) -> Self {
        todo!()
    }

    fn rc_for_type(ty: &Type) -> CodegenResult<(&[RegClass], &[Type])> {
        assert_eq!(*ty, I32);
        Ok((&[RegClass::Int], &[I32]))
    }

    fn canonical_type_for_rc(_rc: RegClass) -> Type {
        todo!()
    }

    fn gen_jump(_target: MachLabel) -> Self {
        todo!()
    }

    fn gen_nop(_preferred_size: usize) -> Self {
        todo!()
    }

    fn gen_nop_units() -> Vec<Vec<u8>> {
        vec![vec![0x13, 0x00, 0x00, 0x00]]
    }

    fn worst_case_size() -> CodeOffset {
        4
    }

    fn worst_case_island_growth() -> CodeOffset {
        0
    }

    fn is_safepoint(&self) -> bool {
        false
    }

    fn function_alignment() -> FunctionAlignment {
        FunctionAlignment {
            minimum: 4,
            preferred: 4,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LabelUse {}

impl MachInstLabelUse for LabelUse {
    const ALIGN: CodeOffset = 4;

    fn max_pos_range(self) -> CodeOffset {
        todo!()
    }

    fn max_neg_range(self) -> CodeOffset {
        todo!()
    }

    fn patch_size(self) -> CodeOffset {
        todo!()
    }

    fn patch(self, _buffer: &mut [u8], _use_offset: CodeOffset, _label_offset: CodeOffset) {
        todo!()
    }

    fn supports_veneer(self) -> bool {
        todo!()
    }

    fn veneer_size(self) -> CodeOffset {
        todo!()
    }

    fn worst_case_veneer_size() -> CodeOffset {
        todo!()
    }

    fn generate_veneer(self, _buffer: &mut [u8], _veneer_offset: CodeOffset) -> (CodeOffset, Self) {
        todo!()
    }

    fn from_reloc(_reloc: Reloc, _addend: Addend) -> Option<Self> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use alloc::vec::Vec;

    use crate::{
        MachBuffer, MachInstEmit, MachInstEmitState, VCodeConstants,
        ir::{Function, Signature, UserFuncName},
        isa::{
            self, CallConv,
            riscv32::{
                self,
                abi::{Riscv32Callee, Riscv32MachineDeps},
                inst::{EmitInfo, EmitState, Inst},
            },
        },
        machinst::{FunctionCalls, SigSet},
        settings::{self, Flags},
    };

    fn empty_callee() -> Riscv32Callee {
        let func = Function::with_name_signature(
            UserFuncName::default(),
            Signature::new(CallConv::SystemV),
        );
        let flags = Flags::new(settings::builder());
        let isa = isa::lookup_by_name("riscv32im-unknown-none-elf")
            .unwrap()
            .finish(flags.clone())
            .unwrap();
        let isa_flags = riscv32::settings::Flags::new(&flags, &riscv32::settings::builder());

        let sigs = SigSet::new::<Riscv32MachineDeps>(&func, &flags).unwrap();
        let mut callee = Riscv32Callee::new(&func, &*isa, &isa_flags, &sigs).unwrap();
        callee
            .compute_frame_layout(&sigs, 0, vec![], FunctionCalls::None)
            .unwrap();
        callee
    }

    fn emit_all(insts: &[Inst]) -> Vec<u8> {
        let callee = empty_callee();
        let mut state = EmitState::new(&callee, Default::default());
        let info = EmitInfo {};
        let mut buf = MachBuffer::<Inst>::new();
        for inst in insts {
            inst.emit(&mut buf, &info, &mut state);
        }
        let mut ctrl_plane = state.take_ctrl_plane();
        buf.finish(&VCodeConstants::default(), &mut ctrl_plane)
            .data()
            .to_vec()
    }

    #[test]
    fn emit_ret() {
        assert_eq!(emit_all(&[Inst::Ret]), [0x67, 0x80, 0x00, 0x00]);
    }

    #[test]
    fn emit_rets() {
        assert_eq!(emit_all(&[Inst::Rets { rets: vec![] }]), []);
    }
}

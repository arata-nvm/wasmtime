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

pub use crate::isa::riscv32::lower::isle::generated_code::{AluOpRRI, MInst};

impl MachInst for MInst {
    type LabelUse = LabelUse;
    type ABIMachineSpec = Riscv32MachineDeps;

    const TRAP_OPCODE: &'static [u8] = &[0; 4];

    fn get_operands(&mut self, collector: &mut impl OperandVisitor) {
        match self {
            Self::Args { args } => {
                for ArgPair { vreg, preg } in args {
                    collector.reg_fixed_def(vreg, *preg);
                }
            }
            Self::Rets { rets } => {
                for RetPair { vreg, preg } in rets {
                    collector.reg_fixed_use(vreg, *preg);
                }
            }
            Self::Ret => {}
            Self::AluRRI { rd, rs, .. } => {
                collector.reg_def(rd);
                collector.reg_use(rs);
            }
            Self::Lui { rd, .. } | Self::LoadExtName { rd, .. } => {
                collector.reg_def(rd);
            }
            Self::Load { rd, base, .. } => {
                collector.reg_def(rd);
                collector.reg_use(base);
            }
            Self::Store { src, base, .. } => {
                collector.reg_use(src);
                collector.reg_use(base);
            }
            Self::Jal { .. } => {}
            Self::Udf { .. } => {}
            Self::Call { info } => {
                let CallInfo { uses, defs, .. } = &mut **info;
                for CallArgPair { vreg, preg } in uses {
                    collector.reg_fixed_use(vreg, *preg);
                }
                for CallRetPair { vreg, location } in defs {
                    match location {
                        RetLocation::Reg(preg, ..) => collector.reg_fixed_def(vreg, *preg),
                        RetLocation::Stack(..) => collector.any_def(vreg),
                    }
                }
                collector.reg_clobbers(info.clobbers);
            }
        }
    }

    fn is_move(&self) -> Option<(Writable<Reg>, Reg)> {
        match self {
            Self::Args { .. } | Self::Rets { .. } | Self::Ret | Self::AluRRI { .. } | Self::Lui { .. } | Self::LoadExtName { .. } | Self::Load { .. } | Self::Store { .. } | Self::Jal { .. } | Self::Udf { .. } | Self::Call { .. } => None,
        }
    }

    fn is_term(&self) -> MachTerminator {
        match self {
            Self::Args { .. } | Self::AluRRI { .. } | Self::Lui { .. } | Self::LoadExtName { .. } | Self::Load { .. } | Self::Store { .. } | Self::Udf { .. } | Self::Call { .. } => MachTerminator::None,
            Self::Rets { .. } | Self::Ret => MachTerminator::Ret,
            Self::Jal { .. } => MachTerminator::Branch,
        }
    }

    fn is_trap(&self) -> bool {
        matches!(self, Self::Udf { .. })
    }

    fn is_args(&self) -> bool {
        todo!()
    }

    fn call_type(&self) -> CallType {
        match self {
            Self::Args { .. } | Self::Rets { .. } | Self::Ret | Self::AluRRI { .. } | Self::Lui { .. } | Self::LoadExtName { .. } | Self::Load { .. } | Self::Store { .. } | Self::Jal { .. } | Self::Udf { .. } => {
                CallType::None
            }
            Self::Call { .. } => CallType::Regular,
        }
    }

    fn is_included_in_clobbers(&self) -> bool {
        match self {
            MInst::Args { .. } => false,
            _ => true,
        }
    }

    fn is_mem_access(&self) -> bool {
        matches!(self, Self::Load { .. } | Self::Store { .. })
    }

    fn gen_move(to_reg: Writable<Reg>, from_reg: Reg, ty: Type) -> Self {
        assert_eq!(ty, I32);
        Self::AluRRI {
            op: AluOpRRI::Addi,
            rd: to_reg,
            rs: from_reg,
            imm: 0,
        }
    }

    fn gen_dummy_use(_reg: Reg) -> Self {
        todo!()
    }

    fn rc_for_type(ty: &Type) -> CodegenResult<(&[RegClass], &[Type])> {
        assert_eq!(*ty, I32);
        Ok((&[RegClass::Int], &[I32]))
    }

    fn canonical_type_for_rc(rc: RegClass) -> Type {
        assert_eq!(rc, RegClass::Int);
        I32
    }

    fn gen_jump(target: MachLabel) -> Self {
        Self::Jal { label: target }
    }

    fn gen_nop(_preferred_size: usize) -> Self {
        todo!()
    }

    fn gen_nop_units() -> Vec<Vec<u8>> {
        vec![vec![0x13, 0x00, 0x00, 0x00]]
    }

    fn worst_case_size() -> CodeOffset {
        8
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
pub enum LabelUse {
    Jal20,
}

impl MachInstLabelUse for LabelUse {
    const ALIGN: CodeOffset = 4;

    fn max_pos_range(self) -> CodeOffset {
        match self {
            Self::Jal20 => (1 << 20) - 2,
        }
    }

    fn max_neg_range(self) -> CodeOffset {
        match self {
            Self::Jal20 => 1 << 20,
        }
    }

    fn patch_size(self) -> CodeOffset {
        4
    }

    fn patch(self, buffer: &mut [u8], use_offset: CodeOffset, label_offset: CodeOffset) {
        let offset = label_offset.wrapping_sub(use_offset);
        let imm = ((offset >> 20) & 0x1) << 31
            | ((offset >> 1) & 0x3ff) << 21
            | ((offset >> 11) & 0x1) << 20
            | ((offset >> 12) & 0xff) << 12;
        let insn = u32::from_le_bytes(buffer[..4].try_into().unwrap());
        buffer[..4].copy_from_slice(&(insn | imm).to_le_bytes());
    }

    fn supports_veneer(self) -> bool {
        todo!()
    }

    fn veneer_size(self) -> CodeOffset {
        todo!()
    }

    fn worst_case_veneer_size() -> CodeOffset {
        0
    }

    fn generate_veneer(self, _buffer: &mut [u8], _veneer_offset: CodeOffset) -> (CodeOffset, Self) {
        todo!()
    }

    fn from_reloc(_reloc: Reloc, _addend: Addend) -> Option<Self> {
        todo!()
    }
}

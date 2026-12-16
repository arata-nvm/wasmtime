use crate::{
    binemit::Reloc,
    ir::UserStackMap,
    isa::riscv32::{
        abi::Riscv32MachineDeps,
        inst::{AluOpRRI, LabelUse, MInst},
    },
    machinst::{Callee, FrameLayout, MachBuffer, MachInst, MachInstEmit, MachInstEmitState},
};
use alloc::string::String;
use cranelift_control::ControlPlane;

pub struct EmitInfo {}

#[derive(Default, Clone, Debug)]
pub struct EmitState {
    frame_layout: FrameLayout,
    ctrl_plane: ControlPlane,
}

impl MachInstEmitState<MInst> for EmitState {
    fn new(abi: &Callee<Riscv32MachineDeps>, ctrl_plane: ControlPlane) -> Self {
        Self {
            frame_layout: abi.frame_layout().clone(),
            ctrl_plane,
        }
    }

    fn pre_safepoint(&mut self, _user_stack_map: Option<UserStackMap>) {
        todo!()
    }

    fn ctrl_plane_mut(&mut self) -> &mut ControlPlane {
        &mut self.ctrl_plane
    }

    fn take_ctrl_plane(self) -> ControlPlane {
        self.ctrl_plane
    }

    fn frame_layout(&self) -> &FrameLayout {
        &self.frame_layout
    }
}

impl MachInstEmit for MInst {
    type State = EmitState;
    type Info = EmitInfo;

    fn emit(&self, code: &mut MachBuffer<Self>, _info: &Self::Info, state: &mut Self::State) {
        let start = code.cur_offset();

        match self {
            Self::Args { .. } => {}
            Self::Rets { .. } => {}
            Self::Ret => {
                // jalr x0, x1, 0
                code.put4(0x00008067);
            }
            Self::AluRRI { op, rd, rs, imm } => {
                let (opcode, funct3) = match op {
                    AluOpRRI::Addi => (0x13, 0x0),
                };
                let x = (*imm as u32) << 20
                    | (rs.to_real_reg().unwrap().hw_enc() as u32) << 15
                    | funct3 << 12
                    | (rd.to_reg().to_real_reg().unwrap().hw_enc() as u32) << 7
                    | opcode;
                code.put4(x);
            }
            Self::Lui { rd, imm } => {
                // lui rd, imm
                let x = (*imm as u32 & 0xfffff) << 12
                    | (rd.to_reg().to_real_reg().unwrap().hw_enc() as u32) << 7
                    | 0x37;
                code.put4(x);
            }
            Self::LoadExtName { rd, name, offset } => {
                let rd = rd.to_reg().to_real_reg().unwrap().hw_enc() as u32;
                // label:
                let label = code.get_label();
                code.bind_label(label, &mut state.ctrl_plane);
                // auipc rd, 0 # R_RISCV_PCREL_HI20 (name)
                code.add_reloc(Reloc::RiscvPCRelHi20, &**name, *offset);
                code.put4(rd << 7 | 0x17);
                // addi rd, rd, 0 # R_RISCV_PCREL_LO12_I (label)
                code.add_reloc(Reloc::RiscvPCRelLo12I, &label, 0);
                code.put4(rd << 15 | rd << 7 | 0x13);
            }
            Self::Load { rd, base, offset } => {
                // lw rd, offset(base)
                let x = (*offset as u32) << 20
                    | (base.to_real_reg().unwrap().hw_enc() as u32) << 15
                    | 0x2 << 12
                    | (rd.to_reg().to_real_reg().unwrap().hw_enc() as u32) << 7
                    | 0x03;
                code.put4(x);
            }
            Self::Store { src, base, offset } => {
                // sw src, offset(base)
                let imm = *offset as u32;
                let x = ((imm >> 5) & 0x7f) << 25
                    | (src.to_real_reg().unwrap().hw_enc() as u32) << 20
                    | (base.to_real_reg().unwrap().hw_enc() as u32) << 15
                    | 0x2 << 12
                    | (imm & 0x1f) << 7
                    | 0x23;
                code.put4(x);
            }
            Self::Jal { label } => {
                let start = code.cur_offset();
                code.use_label_at_offset(start, *label, LabelUse::Jal20);
                code.add_uncond_branch(start, start + 4, *label);
                // jal x0, 0
                code.put4(0x0000006f);
            }
            Self::Call { info } => {
                code.add_reloc(Reloc::RiscvCallPlt, &info.dest, 0);
                // auipc ra, 0
                code.put4(0x00000097);
                // jalr ra, 0(ra)
                code.put4(0x000080e7);
                code.add_call_site();
            }
            Self::Udf { trap_code } => {
                code.add_trap(*trap_code);
                code.put_data(Self::TRAP_OPCODE);
            }
        }

        debug_assert!(
            code.cur_offset() - start <= Self::worst_case_size(),
            "{self:?} is larger than worst_case_size()"
        );
    }

    fn pretty_print_inst(&self, _state: &mut Self::State) -> String {
        todo!()
    }
}

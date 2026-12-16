use crate::{
    CodegenResult,
    ir::{AbiParam, ArgumentExtension, Signature, Type, types::I32},
    isa::{
        CallConv,
        riscv32::{
            self,
            inst::{AluOpRRI, MInst, fp_reg, link_reg, px_reg, stack_reg, x_reg},
        },
    },
    machinst::{
        ABIArg, ABIArgLocation, ABIMachineSpec, ArgPair, ArgsAccumulator, ArgsOrRets, Callee,
        FrameLayout, FunctionCalls, MachInst, RealReg, Reg, RetPair, SmallInstVec, StackAMode,
        Writable,
    },
    settings,
};
use alloc::vec::Vec;
use regalloc2::{MachineEnv, PRegSet, RegClass};
use smallvec::{SmallVec, smallvec};

/// Required alignment of `sp`.
const STACK_ALIGN: u32 = 16;

/// Size of the area holding the saved `ra` and `s0`, padded to keep `sp` aligned.
const SETUP_AREA_SIZE: u32 = STACK_ALIGN;

pub(crate) type Riscv32Callee = Callee<Riscv32MachineDeps>;

pub struct Riscv32MachineDeps;

impl ABIMachineSpec for Riscv32MachineDeps {
    type I = MInst;
    type F = riscv32::settings::Flags;

    const STACK_ARG_RET_SIZE_LIMIT: u32 = 128 * 1024 * 1024;

    fn word_bits() -> u32 {
        32
    }

    fn stack_align(_call_conv: CallConv) -> u32 {
        STACK_ALIGN
    }

    fn compute_arg_locs(
        _call_conv: CallConv,
        _flags: &settings::Flags,
        params: &[AbiParam],
        _args_or_rets: ArgsOrRets,
        add_ret_area_ptr: bool,
        mut args: ArgsAccumulator,
    ) -> CodegenResult<(u32, Option<usize>)> {
        assert!(params.len() < 8);
        assert!(!add_ret_area_ptr);
        for (param, reg) in params.iter().zip(10..=17) {
            assert_eq!(param.value_type, I32);
            args.push(ABIArg::reg(
                x_reg(reg).to_real_reg().unwrap(),
                param.value_type,
                param.extension,
                param.purpose,
            ));
        }
        CodegenResult::Ok((0, None))
    }

    fn gen_load_stack(_mem: StackAMode, _into_reg: Writable<Reg>, _ty: Type) -> Self::I {
        todo!()
    }

    fn gen_store_stack(_mem: StackAMode, _from_reg: Reg, _ty: Type) -> Self::I {
        todo!()
    }

    fn gen_move(_to_reg: Writable<Reg>, _from_reg: Reg, _ty: Type) -> Self::I {
        todo!()
    }

    fn gen_extend(
        _to_reg: Writable<Reg>,
        _from_reg: Reg,
        _is_signed: bool,
        _from_bits: u8,
        _to_bits: u8,
    ) -> Self::I {
        todo!()
    }

    fn gen_args(args: Vec<ArgPair>) -> Self::I {
        MInst::Args { args }
    }

    fn gen_rets(rets: Vec<RetPair>) -> Self::I {
        MInst::Rets { rets }
    }

    fn gen_add_imm(
        _call_conv: CallConv,
        _into_reg: Writable<Reg>,
        _from_reg: Reg,
        _imm: u32,
    ) -> SmallInstVec<Self::I> {
        todo!()
    }

    fn gen_stack_lower_bound_trap(_limit_reg: Reg) -> SmallInstVec<Self::I> {
        todo!()
    }

    fn gen_get_stack_addr(mem: StackAMode, into_reg: Writable<Reg>) -> Self::I {
        let offset = match mem {
            StackAMode::Slot(offset) => offset,
            StackAMode::IncomingArg(..) | StackAMode::OutgoingArg(..) => todo!(),
        };
        assert!(
            (0..2048).contains(&offset),
            "stack offsets beyond 12 bits are not supported yet"
        );
        MInst::AluRRI {
            op: AluOpRRI::Addi,
            rd: into_reg,
            rs: stack_reg(),
            imm: offset as i32,
        }
    }

    fn get_stacklimit_reg(_call_conv: CallConv) -> Reg {
        todo!()
    }

    fn gen_load_base_offset(
        _into_reg: Writable<Reg>,
        _base: Reg,
        _offset: i32,
        _ty: Type,
    ) -> Self::I {
        todo!()
    }

    fn gen_store_base_offset(_base: Reg, _offset: i32, _from_reg: Reg, _ty: Type) -> Self::I {
        todo!()
    }

    fn gen_sp_reg_adjust(amount: i32) -> SmallInstVec<Self::I> {
        if amount == 0 {
            return SmallVec::new();
        }
        assert!(
            (-2048..2048).contains(&amount),
            "stack adjustments beyond 12 bits are not supported yet"
        );
        smallvec![MInst::AluRRI {
            op: AluOpRRI::Addi,
            rd: Writable::from_reg(stack_reg()),
            rs: stack_reg(),
            imm: amount,
        }]
    }

    fn compute_frame_layout(
        _call_conv: CallConv,
        flags: &settings::Flags,
        _sig: &Signature,
        regs: &[Writable<RealReg>],
        function_calls: FunctionCalls,
        incoming_args_size: u32,
        tail_args_size: u32,
        stackslots_size: u32,
        fixed_frame_storage_size: u32,
        outgoing_args_size: u32,
    ) -> FrameLayout {
        let mut clobbered_callee_saves: Vec<Writable<RealReg>> = regs
            .iter()
            .cloned()
            .filter(|reg| CALLEE_SAVED_INT_REGS.contains(reg.to_reg().into()))
            .collect();
        clobbered_callee_saves.sort_unstable();
        let clobber_size = (clobbered_callee_saves.len() as u32 * 4).next_multiple_of(STACK_ALIGN);

        let has_calls = function_calls != FunctionCalls::None;
        let has_stack_args = incoming_args_size > 0;
        let has_fixed_frame_storage = fixed_frame_storage_size > 0;
        let setup_area_size = if flags.preserve_frame_pointers()
            || has_calls
            || has_stack_args
            || has_fixed_frame_storage
            || clobber_size > 0
        {
            SETUP_AREA_SIZE
        } else {
            0
        };

        FrameLayout {
            word_bytes: 4,
            incoming_args_size,
            tail_args_size,
            setup_area_size,
            clobber_size,
            fixed_frame_storage_size,
            stackslots_size,
            outgoing_args_size,
            clobbered_callee_saves,
            function_calls,
        }
    }

    fn gen_prologue_frame_setup(
        _call_conv: CallConv,
        _flags: &settings::Flags,
        _isa_flags: &Self::F,
        frame_layout: &FrameLayout,
    ) -> SmallInstVec<Self::I> {
        let mut insts = SmallInstVec::new();
        if frame_layout.setup_area_size > 0 {
            debug_assert!(frame_layout.setup_area_size >= 2 * frame_layout.word_bytes);
            debug_assert!(frame_layout.setup_area_size.is_multiple_of(STACK_ALIGN));
            // addi sp, sp, -setup_area_size
            insts.extend(Self::gen_sp_reg_adjust(
                -(frame_layout.setup_area_size as i32),
            ));
            // sw ra, 4(sp)
            insts.push(MInst::Store {
                src: link_reg(),
                base: stack_reg(),
                offset: 4,
            });
            // sw s0, 0(sp)
            insts.push(MInst::Store {
                src: fp_reg(),
                base: stack_reg(),
                offset: 0,
            });
            // mv s0, sp
            insts.push(MInst::gen_move(
                Writable::from_reg(fp_reg()),
                stack_reg(),
                I32,
            ));
        }
        insts
    }

    fn gen_epilogue_frame_restore(
        _call_conv: CallConv,
        _flags: &settings::Flags,
        _isa_flags: &Self::F,
        frame_layout: &FrameLayout,
    ) -> SmallInstVec<Self::I> {
        let mut insts = SmallInstVec::new();
        if frame_layout.setup_area_size > 0 {
            // lw ra, 4(sp)
            insts.push(MInst::Load {
                rd: Writable::from_reg(link_reg()),
                base: stack_reg(),
                offset: 4,
            });
            // lw s0, 0(sp)
            insts.push(MInst::Load {
                rd: Writable::from_reg(fp_reg()),
                base: stack_reg(),
                offset: 0,
            });
            // addi sp, sp, setup_area_size
            insts.extend(Self::gen_sp_reg_adjust(frame_layout.setup_area_size as i32));
        }
        insts
    }

    fn gen_return(
        _call_conv: CallConv,
        _isa_flags: &Self::F,
        _frame_layout: &FrameLayout,
    ) -> SmallInstVec<Self::I> {
        smallvec![MInst::Ret]
    }

    fn gen_probestack(_insts: &mut SmallInstVec<Self::I>, _frame_size: u32) {
        todo!()
    }

    fn gen_inline_probestack(
        _insts: &mut SmallInstVec<Self::I>,
        _call_conv: CallConv,
        _frame_size: u32,
        _guard_size: u32,
    ) {
        todo!()
    }

    fn gen_clobber_save(
        _call_conv: CallConv,
        _flags: &settings::Flags,
        frame_layout: &FrameLayout,
    ) -> SmallVec<[Self::I; 16]> {
        let mut insts = SmallVec::new();
        let stack_size = frame_layout.clobber_size
            + frame_layout.fixed_frame_storage_size
            + frame_layout.outgoing_args_size;
        insts.extend(Self::gen_sp_reg_adjust(-(stack_size as i32)));
        for (n, reg) in (1u32..).zip(&frame_layout.clobbered_callee_saves) {
            insts.push(MInst::Store {
                src: reg.to_reg().into(),
                base: stack_reg(),
                offset: (stack_size - n * 4) as i32,
            });
        }
        insts
    }

    fn gen_clobber_restore(
        _call_conv: CallConv,
        _flags: &settings::Flags,
        frame_layout: &FrameLayout,
    ) -> SmallVec<[Self::I; 16]> {
        let mut insts = SmallVec::new();
        let stack_size = frame_layout.clobber_size
            + frame_layout.fixed_frame_storage_size
            + frame_layout.outgoing_args_size;
        for (n, reg) in (1u32..).zip(&frame_layout.clobbered_callee_saves) {
            insts.push(MInst::Load {
                rd: Writable::from_reg(reg.to_reg().into()),
                base: stack_reg(),
                offset: (stack_size - n * 4) as i32,
            });
        }
        insts.extend(Self::gen_sp_reg_adjust(stack_size as i32));
        insts
    }

    fn gen_memcpy<F: FnMut(Type) -> Writable<Reg>>(
        _call_conv: CallConv,
        _dst: Reg,
        _src: Reg,
        _size: usize,
        _alloc_tmp: F,
    ) -> SmallVec<[Self::I; 8]> {
        todo!()
    }

    fn get_number_of_spillslots_for_value(
        _rc: RegClass,
        _target_vector_bytes: u32,
        _isa_flags: &Self::F,
    ) -> u32 {
        todo!()
    }

    fn get_machine_env(_flags: &settings::Flags, _call_conv: CallConv) -> &MachineEnv {
        static MACHINE_ENV: MachineEnv = create_machine_env();
        &MACHINE_ENV
    }

    fn get_regs_clobbered_by_call(_call_conv_of_callee: CallConv, _is_exception: bool) -> PRegSet {
        CALL_CLOBBERS
    }

    fn get_ext_mode(
        _call_conv: CallConv,
        specified: ArgumentExtension,
        _location: ABIArgLocation,
    ) -> ArgumentExtension {
        specified
    }

    fn retval_temp_reg(_call_conv_of_callee: CallConv) -> Writable<Reg> {
        todo!()
    }
}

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

/// `s1`, and `s2`-`s11`
const CALLEE_SAVED_INT_REGS: PRegSet = PRegSet::empty()
    .with(px_reg(9))
    .with(px_reg(18))
    .with(px_reg(19))
    .with(px_reg(20))
    .with(px_reg(21))
    .with(px_reg(22))
    .with(px_reg(23))
    .with(px_reg(24))
    .with(px_reg(25))
    .with(px_reg(26))
    .with(px_reg(27));

/// `ra`, `t0`-`t6`, and `a0`-`a7`.
const CALL_CLOBBERS: PRegSet = PRegSet::empty()
    .with(px_reg(1))
    .with(px_reg(5))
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
        non_preferred_regs_by_class: [CALLEE_SAVED_INT_REGS, PRegSet::empty(), PRegSet::empty()],
        scratch_by_class: [None, None, None],
        fixed_stack_slots: vec![],
    }
}

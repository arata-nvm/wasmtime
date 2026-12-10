use crate::{
    CodegenResult,
    ir::{AbiParam, ArgumentExtension, Signature, Type, types::I32},
    isa::{
        CallConv,
        riscv32::{
            self,
            inst::{MInst, regs::px_reg, x_reg},
        },
    },
    machinst::{
        ABIArg, ABIArgLocation, ABIMachineSpec, ArgPair, ArgsAccumulator, ArgsOrRets, Callee,
        FrameLayout, FunctionCalls, RealReg, Reg, RetPair, SmallInstVec, StackAMode, Writable,
    },
    settings,
};
use alloc::vec::Vec;
use regalloc2::{MachineEnv, PRegSet, RegClass};
use smallvec::{SmallVec, smallvec};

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
        16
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

    fn gen_get_stack_addr(_mem: StackAMode, _into_reg: Writable<Reg>) -> Self::I {
        todo!()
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

    fn gen_sp_reg_adjust(_amount: i32) -> SmallInstVec<Self::I> {
        todo!()
    }

    fn compute_frame_layout(
        _call_conv: CallConv,
        _flags: &settings::Flags,
        _sig: &Signature,
        _regs: &[Writable<RealReg>],
        function_calls: FunctionCalls,
        incoming_args_size: u32,
        tail_args_size: u32,
        stackslots_size: u32,
        fixed_frame_storage_size: u32,
        outgoing_args_size: u32,
    ) -> FrameLayout {
        FrameLayout {
            word_bytes: 4,
            incoming_args_size,
            tail_args_size,
            setup_area_size: 0,
            clobber_size: 0,
            fixed_frame_storage_size,
            stackslots_size,
            outgoing_args_size,
            clobbered_callee_saves: vec![],
            function_calls,
        }
    }

    fn gen_prologue_frame_setup(
        _call_conv: CallConv,
        _flags: &settings::Flags,
        _isa_flags: &Self::F,
        _frame_layout: &FrameLayout,
    ) -> SmallInstVec<Self::I> {
        SmallInstVec::new()
    }

    fn gen_epilogue_frame_restore(
        _call_conv: CallConv,
        _flags: &settings::Flags,
        _isa_flags: &Self::F,
        _frame_layout: &FrameLayout,
    ) -> SmallInstVec<Self::I> {
        SmallInstVec::new()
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
        _frame_layout: &FrameLayout,
    ) -> SmallVec<[Self::I; 16]> {
        SmallVec::new()
    }

    fn gen_clobber_restore(
        _call_conv: CallConv,
        _flags: &settings::Flags,
        _frame_layout: &FrameLayout,
    ) -> SmallVec<[Self::I; 16]> {
        SmallVec::new()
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
        todo!()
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

const fn create_machine_env() -> MachineEnv {
    MachineEnv {
        preferred_regs_by_class: [CALLER_SAVED_INT_REGS, PRegSet::empty(), PRegSet::empty()],
        non_preferred_regs_by_class: [PRegSet::empty(), PRegSet::empty(), PRegSet::empty()],
        scratch_by_class: [None, None, None],
        fixed_stack_slots: vec![],
    }
}

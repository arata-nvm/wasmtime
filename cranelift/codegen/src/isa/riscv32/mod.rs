//! risc-v 32-bit Instruction Set Architecture.

#[cfg(feature = "unwind")]
use crate::isa::unwind::{UnwindInfo, UnwindInfoKind};
use crate::{
    CodegenError, CodegenResult,
    dominator_tree::DominatorTree,
    ir::{self, ArgumentExtension, Function, Type},
    isa::{self, FunctionAlignment, IsaFlagsHashKey, OwnedTargetIsa, TargetIsa, riscv32},
    machinst::{
        CompiledCode, CompiledCodeStencil, MachInst, Reg, SigSet, TextSectionBuilder, VCode,
        compile,
    },
    settings::{Builder, Flags, Value},
};
use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;
use cranelift_control::ControlPlane;
use target_lexicon::{Architecture, Triple};

mod abi;
pub(crate) mod inst;
mod lower;
mod settings;

/// An riscv64 backend.
pub struct Riscv32Backend {
    triple: Triple,
    flags: Flags,
    isa_flags: riscv32::settings::Flags,
}

impl Riscv32Backend {
    /// Create new riscv32 backend with the given (shared) flags.
    pub fn new_with_flags(
        triple: Triple,
        flags: Flags,
        isa_flags: riscv32::settings::Flags,
    ) -> Self {
        Self {
            triple,
            flags,
            isa_flags,
        }
    }

    fn compile_vcode(
        &self,
        func: &Function,
        domtree: &DominatorTree,
        regalloc_ctx: &mut regalloc2::Ctx,
        ctrl_plane: &mut ControlPlane,
    ) -> CodegenResult<VCode<inst::Inst>> {
        let sigs = SigSet::new::<abi::Riscv32MachineDeps>(func, &self.flags)?;
        let abi = abi::Riscv32Callee::new(func, self, &self.isa_flags, &sigs)?;
        compile::compile::<Riscv32Backend>(
            func,
            domtree,
            regalloc_ctx,
            self,
            abi,
            inst::EmitInfo {},
            sigs,
            ctrl_plane,
        )
    }
}

impl TargetIsa for Riscv32Backend {
    fn name(&self) -> &'static str {
        "riscv32"
    }

    fn triple(&self) -> &Triple {
        &self.triple
    }

    fn flags(&self) -> &Flags {
        &self.flags
    }

    fn isa_flags(&self) -> Vec<Value> {
        self.isa_flags.iter().collect()
    }

    fn isa_flags_hash_key(&self) -> IsaFlagsHashKey<'_> {
        IsaFlagsHashKey(self.isa_flags.hash_key())
    }

    fn dynamic_vector_bytes(&self, _dynamic_ty: ir::Type) -> u32 {
        0
    }

    fn compile_function(
        &self,
        func: &Function,
        domtree: &DominatorTree,
        regalloc_ctx: &mut regalloc2::Ctx,
        want_disasm: bool,
        ctrl_plane: &mut ControlPlane,
    ) -> CodegenResult<CompiledCodeStencil> {
        let vcode = self.compile_vcode(func, domtree, regalloc_ctx, ctrl_plane)?;
        let result = vcode.emit(&regalloc_ctx.output, want_disasm, &self.flags, ctrl_plane)?;
        Ok(CompiledCodeStencil(CompiledCode {
            buffer: result.buffer,
            vcode: result.disasm,
            value_labels_ranges: result.value_labels_ranges,
            bb_starts: result.bb_offsets,
            bb_edges: result.bb_edges,
        }))
    }

    #[cfg(feature = "unwind")]
    fn emit_unwind_info(
        &self,
        _result: &CompiledCode,
        _kind: UnwindInfoKind,
    ) -> CodegenResult<Option<UnwindInfo>> {
        CodegenResult::Err(CodegenError::Unsupported("not implemented".into()))
    }

    fn text_section_builder(&self, _num_labeled_funcs: usize) -> Box<dyn TextSectionBuilder> {
        todo!()
    }

    fn function_alignment(&self) -> FunctionAlignment {
        inst::Inst::function_alignment()
    }

    fn page_size_align_log2(&self) -> u8 {
        debug_assert_eq!(1 << 12, 0x1000);
        12
    }

    fn pretty_print_reg(&self, reg: Reg, _size: u8) -> String {
        format!("{reg:?}")
    }

    fn has_native_fma(&self) -> bool {
        false
    }

    fn has_round(&self) -> bool {
        false
    }

    fn has_blendv_lowering(&self, _ty: Type) -> bool {
        false
    }

    fn has_x86_pshufb_lowering(&self) -> bool {
        false
    }

    fn has_x86_pmulhrsw_lowering(&self) -> bool {
        false
    }

    fn has_x86_pmaddubsw_lowering(&self) -> bool {
        false
    }

    fn default_argument_extension(&self) -> ArgumentExtension {
        ArgumentExtension::None
    }
}

impl fmt::Display for Riscv32Backend {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.debug_struct("Riscv32Backend")
            .field("name", &self.name())
            .field("triple", &self.triple())
            .field("flags", &format!("{}", self.flags()))
            .finish()
    }
}

/// Create a new `isa::Builder`
pub fn isa_builder(triple: Triple) -> isa::Builder {
    match triple.architecture {
        Architecture::Riscv32(..) => {}
        _ => unreachable!(),
    }
    isa::Builder {
        triple,
        setup: riscv32::settings::builder(),
        constructor: isa_constructor,
    }
}

fn isa_constructor(
    triple: Triple,
    shared_flags: Flags,
    builder: &Builder,
) -> CodegenResult<OwnedTargetIsa> {
    let isa_flags = riscv32::settings::Flags::new(&shared_flags, builder);
    let backend = Riscv32Backend::new_with_flags(triple, shared_flags, isa_flags);
    Ok(backend.wrapped())
}

#[cfg(test)]
mod tests {
    use target_lexicon::triple;

    use crate::cursor::{Cursor, FuncCursor};
    use crate::ir::{AbiParam, Function, InstBuilder, Type};
    use crate::isa::OwnedTargetIsa;
    use crate::opts::I32;
    use crate::settings;
    use crate::{Context, isa};

    fn riscv32() -> OwnedTargetIsa {
        let triple = triple!("riscv32im-unknown-none-elf");
        let flags = settings::Flags::new(settings::builder());
        isa::lookup(triple).unwrap().finish(flags).unwrap()
    }

    #[test]
    fn lookup_riscv32() {
        assert_eq!(riscv32().name(), "riscv32");
    }

    #[test]
    fn compile_empty_function() {
        let mut func = Function::new();
        let block0 = func.dfg.make_block();
        let mut pos = FuncCursor::new(&mut func);
        pos.insert_block(block0);
        pos.ins().return_(&[]);

        let mut ctx = Context::for_function(func);
        let code = ctx.compile(&*riscv32(), &mut Default::default()).unwrap();
        assert_eq!(code.code_buffer(), [0x67, 0x80, 0x00, 0x00]);
    }

    #[test]
    fn compile_return_42() {
        let mut func = Function::new();
        func.signature.returns.push(AbiParam::new(I32));
        let block0 = func.dfg.make_block();
        let mut pos = FuncCursor::new(&mut func);
        pos.insert_block(block0);
        let c = pos.ins().iconst(I32, 42);
        pos.ins().return_(&[c]);

        let mut ctx = Context::for_function(func);
        let code = ctx.compile(&*riscv32(), &mut Default::default()).unwrap();
        assert_eq!(
            code.code_buffer(),
            [0x13, 0x05, 0xa0, 0x02, 0x67, 0x80, 0x00, 0x00]
        );
    }
}

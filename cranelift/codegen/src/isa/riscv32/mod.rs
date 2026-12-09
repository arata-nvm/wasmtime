//! risc-v 32-bit Instruction Set Architecture.

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;
use cranelift_control::ControlPlane;
use target_lexicon::{Architecture, Triple};

use crate::dominator_tree::DominatorTree;
use crate::ir::{ArgumentExtension, Function, Type};
use crate::isa::riscv32::settings as riscv_settings;
use crate::isa::{
    Builder as IsaBuilder, FunctionAlignment, IsaFlagsHashKey, OwnedTargetIsa, TargetIsa,
};
use crate::settings::Flags;
use crate::{
    CodegenError, CodegenResult, CompiledCode, CompiledCodeStencil, Reg, TextSectionBuilder, ir,
    settings as shared_settings,
};

mod abi;
pub(crate) mod inst;
mod settings;

#[cfg(feature = "unwind")]
use crate::isa::unwind::{UnwindInfo, UnwindInfoKind};

/// An riscv64 backend.
pub struct Riscv32Backend {
    triple: Triple,
    flags: shared_settings::Flags,
    isa_flags: riscv_settings::Flags,
}

impl Riscv32Backend {
    /// Create new riscv32 backend with the given (shared) flags.
    pub fn new_with_flags(
        triple: Triple,
        flags: shared_settings::Flags,
        isa_flags: riscv_settings::Flags,
    ) -> Self {
        Self {
            triple,
            flags,
            isa_flags,
        }
    }
}

impl TargetIsa for Riscv32Backend {
    fn name(&self) -> &'static str {
        "riscv32"
    }

    fn triple(&self) -> &Triple {
        &self.triple
    }

    fn flags(&self) -> &shared_settings::Flags {
        &self.flags
    }

    fn isa_flags(&self) -> Vec<shared_settings::Value> {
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
        _func: &Function,
        _domtree: &DominatorTree,
        _regalloc_ctx: &mut regalloc2::Ctx,
        _want_disasm: bool,
        _ctrl_plane: &mut ControlPlane,
    ) -> CodegenResult<CompiledCodeStencil> {
        CodegenResult::Err(CodegenError::Unsupported("not implemented".into()))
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
        FunctionAlignment {
            minimum: 4,
            preferred: 4,
        }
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
pub fn isa_builder(triple: Triple) -> IsaBuilder {
    match triple.architecture {
        Architecture::Riscv32(..) => {}
        _ => unreachable!(),
    }
    IsaBuilder {
        triple,
        setup: riscv_settings::builder(),
        constructor: isa_constructor,
    }
}

fn isa_constructor(
    triple: Triple,
    shared_flags: Flags,
    builder: &shared_settings::Builder,
) -> CodegenResult<OwnedTargetIsa> {
    let isa_flags = riscv_settings::Flags::new(&shared_flags, builder);
    let backend = Riscv32Backend::new_with_flags(triple, shared_flags, isa_flags);
    Ok(backend.wrapped())
}

#[cfg(test)]
mod tests {
    use target_lexicon::triple;

    use crate::isa;
    use crate::settings;

    #[test]
    fn lookup_riscv32() {
        let triple = triple!("riscv32im-unknown-none-elf");
        let flags = settings::Flags::new(settings::builder());
        let isa = isa::lookup(triple).unwrap().finish(flags).unwrap();
        assert_eq!(isa.name(), "riscv32");
    }
}

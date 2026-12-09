use crate::cdsl::{isa::TargetIsa, settings::SettingGroupBuilder};

pub(crate) fn define() -> TargetIsa {
    let settings = SettingGroupBuilder::new("riscv32");
    TargetIsa::new("riscv32", settings.build())
}

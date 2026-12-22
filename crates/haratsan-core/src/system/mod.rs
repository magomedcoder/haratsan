mod cpu;
mod gpu;
mod os;
mod power;
mod report;

pub use cpu::{CpuFeatures, CpuInfo, detect_cpu};
pub use gpu::{GpuInfo, MemoryKind, detect_gpus};
pub use os::{LoadAverage, OsInfo, detect as detect_os};
pub use power::{PowerInfo, PowerSource, ThermalInfo, detect_power};
pub use report::{detect_and_format, format_report};

use crate::i18n::{self, Msg};

pub(crate) fn field_line(out: &mut String, label: Msg, value: &str) {
    out.push_str(&format!("  {:<17}: {value}\n", i18n::t(label)));
}

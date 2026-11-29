use crate::format::format_bytes;
use sysinfo::{CpuRefreshKind, MemoryRefreshKind, RefreshKind, System};

#[derive(Debug, Clone)]
pub struct CpuInfo {
    pub brand: String,
    pub vendor: String,
    pub arch: String,
    pub physical_cores: Option<usize>,
    pub logical_cores: usize,
    pub frequency_mhz: u64,
    pub total_memory_bytes: u64,
    pub available_memory_bytes: u64,
    pub features: CpuFeatures,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CpuFeatures {
    pub sse4_2: bool,
    pub avx2: bool,
    pub avx512f: bool,
    pub neon: bool,
    pub sve: bool,
    pub sve2: bool,
    pub dotprod: bool,
    pub i8mm: bool,
    pub fp16: bool,
    pub bf16: bool,
}

fn detect_cpu_features() -> CpuFeatures {
    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    {
        CpuFeatures {
            sse4_2: is_x86_feature_detected!("sse4.2"),
            avx2: is_x86_feature_detected!("avx2"),
            avx512f: is_x86_feature_detected!("avx512f"),
            ..CpuFeatures::default()
        }
    }
    #[cfg(target_arch = "aarch64")]
    {
        CpuFeatures {
            neon: std::arch::is_aarch64_feature_detected!("neon"),
            sve: std::arch::is_aarch64_feature_detected!("sve"),
            sve2: std::arch::is_aarch64_feature_detected!("sve2"),
            dotprod: std::arch::is_aarch64_feature_detected!("dotprod"),
            i8mm: std::arch::is_aarch64_feature_detected!("i8mm"),
            fp16: std::arch::is_aarch64_feature_detected!("fp16"),
            bf16: std::arch::is_aarch64_feature_detected!("bf16"),
            ..CpuFeatures::default()
        }
    }
    #[cfg(not(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64")))]
    {
        CpuFeatures::default()
    }
}

pub fn detect_cpu() -> CpuInfo {
    let mut sys = System::new_with_specifics(
        RefreshKind::nothing()
            .with_cpu(CpuRefreshKind::everything())
            .with_memory(MemoryRefreshKind::everything()),
    );
    sys.refresh_cpu_all();
    sys.refresh_memory();

    let cpus = sys.cpus();
    let brand = cpus
        .first()
        .map(|c| c.brand().trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "unknown".to_string());
    let vendor = cpus
        .first()
        .map(|c| c.vendor_id().trim().to_string())
        .unwrap_or_default();
    let frequency_mhz = cpus.iter().map(|c| c.frequency()).max().unwrap_or(0);

    CpuInfo {
        brand,
        vendor,
        arch: System::cpu_arch(),
        physical_cores: sys.physical_core_count(),
        logical_cores: cpus.len(),
        frequency_mhz,
        total_memory_bytes: sys.total_memory(),
        available_memory_bytes: sys.available_memory(),
        features: detect_cpu_features(),
    }
}

pub(crate) fn format_section(cpu: &CpuInfo) -> String {
    use crate::i18n::{self, Msg};
    use super::field_line;

    let mut out = format!("{}\n", i18n::t(Msg::SysSectionCpu));
    field_line(&mut out, Msg::SysLabelModel, &cpu.brand);
    if !cpu.vendor.is_empty() {
        field_line(&mut out, Msg::SysLabelVendor, &cpu.vendor);
    }
    field_line(&mut out, Msg::SysLabelArchitecture, &cpu.arch);
    field_line(
        &mut out,
        Msg::SysLabelPhysicalCores,
        &cpu.physical_cores
            .map(|c| c.to_string())
            .unwrap_or_else(|| i18n::t(Msg::SysUnknown).to_string()),
    );
    field_line(
        &mut out,
        Msg::SysLabelLogicalCores,
        &cpu.logical_cores.to_string(),
    );
    if cpu.frequency_mhz > 0 {
        field_line(
            &mut out,
            Msg::SysLabelFrequency,
            &format!("{:.2} GHz", cpu.frequency_mhz as f64 / 1000.0),
        );
    }
    field_line(
        &mut out,
        Msg::SysLabelMemoryTotal,
        &format_bytes(cpu.total_memory_bytes),
    );
    field_line(
        &mut out,
        Msg::SysLabelMemoryAvailable,
        &format_bytes(cpu.available_memory_bytes),
    );
    for (label, present) in feature_rows(&cpu.features) {
        field_line(
            &mut out,
            label,
            i18n::t(if present { Msg::SysYes } else { Msg::SysNo }),
        );
    }
    out
}

fn feature_rows(f: &CpuFeatures) -> Vec<(crate::i18n::Msg, bool)> {
    use crate::i18n::Msg;
    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    {
        vec![
            (Msg::SysFeatureSse42, f.sse4_2),
            (Msg::SysFeatureAvx2, f.avx2),
            (Msg::SysFeatureAvx512f, f.avx512f),
        ]
    }
    #[cfg(target_arch = "aarch64")]
    {
        vec![
            (Msg::SysFeatureNeon, f.neon),
            (Msg::SysFeatureSve, f.sve),
            (Msg::SysFeatureSve2, f.sve2),
            (Msg::SysFeatureDotprod, f.dotprod),
            (Msg::SysFeatureI8mm, f.i8mm),
            (Msg::SysFeatureFp16, f.fp16),
            (Msg::SysFeatureBf16, f.bf16),
        ]
    }
    #[cfg(not(any(target_arch = "x86", target_arch = "x86_64", target_arch = "aarch64")))]
    {
        let _ = f;
        Vec::new()
    }
}

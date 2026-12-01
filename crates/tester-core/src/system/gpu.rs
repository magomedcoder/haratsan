use crate::format::format_bytes;
use std::process::Command;

#[derive(Debug, Clone)]
pub struct GpuInfo {
    pub vendor: String,
    pub name: String,
    pub vram_total_bytes: Option<u64>,
    pub vram_used_bytes: Option<u64>,
    pub driver: Option<String>,
    pub memory_kind: MemoryKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MemoryKind {
    Dedicated,
    Shared,
    Unknown,
}

impl MemoryKind {
    fn label(self) -> &'static str {
        use crate::i18n::{self, Msg};
        match self {
            MemoryKind::Dedicated => i18n::t(Msg::SysMemDedicated),
            MemoryKind::Shared => i18n::t(Msg::SysMemShared),
            MemoryKind::Unknown => i18n::t(Msg::SysMemUnknown),
        }
    }
}

pub fn detect_gpus(total_memory_bytes: u64) -> Vec<GpuInfo> {
    let mut gpus = detect_nvidia_gpus();
    if gpus.is_empty() {
        #[cfg(target_os = "linux")]
        gpus.extend(detect_linux_drm_names(total_memory_bytes));
        let _ = total_memory_bytes;
    }
    gpus
}

fn detect_nvidia_gpus() -> Vec<GpuInfo> {
    let Ok(output) = Command::new("nvidia-smi")
        .args([
            "--query-gpu=name,memory.total,memory.used,driver_version",
            "--format=csv,noheader,nounits",
        ])
        .output()
    else {
        return Vec::new();
    };
    if !output.status.success() {
        return Vec::new();
    }
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| {
            let parts: Vec<_> = line.split(',').map(|s| s.trim()).collect();
            if parts.len() < 4 {
                return None;
            }
            let total_mib = parts[1].parse::<u64>().ok();
            let used_mib = parts[2].parse::<u64>().ok();
            Some(GpuInfo {
                vendor: "NVIDIA".into(),
                name: parts[0].to_string(),
                vram_total_bytes: total_mib.map(|m| m * 1024 * 1024),
                vram_used_bytes: used_mib.map(|m| m * 1024 * 1024),
                driver: Some(parts[3].to_string()).filter(|s| !s.is_empty()),
                memory_kind: MemoryKind::Dedicated,
            })
        })
        .collect()
}

#[cfg(target_os = "linux")]
fn detect_linux_drm_names(total_memory_bytes: u64) -> Vec<GpuInfo> {
    let Ok(entries) = std::fs::read_dir("/sys/class/drm") else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for ent in entries.flatten() {
        let name = ent.file_name().to_string_lossy().into_owned();
        if !name.starts_with("card") || name.contains('-') {
            continue;
        }
        let device = ent.path().join("device");
        let vendor = std::fs::read_to_string(device.join("vendor"))
            .ok()
            .map(|s| s.trim().to_string())
            .unwrap_or_else(|| "unknown".into());
        let device_id = std::fs::read_to_string(device.join("device"))
            .ok()
            .map(|s| s.trim().to_string())
            .unwrap_or_default();
        let label = format!("{name} ({vendor} {device_id})");
        out.push(GpuInfo {
            vendor,
            name: label,
            vram_total_bytes: Some(total_memory_bytes).filter(|&b| b > 0),
            vram_used_bytes: None,
            driver: None,
            memory_kind: MemoryKind::Unknown,
        });
    }
    out
}

pub(crate) fn format_section(gpus: &[GpuInfo]) -> String {
    use super::field_line;
    use crate::i18n::{self, Msg};

    if gpus.is_empty() {
        return String::new();
    }
    let mut out = format!("\n{}\n", i18n::t(Msg::SysSectionGpu));
    for (i, gpu) in gpus.iter().enumerate() {
        if gpus.len() > 1 {
            out.push_str(&format!(
                "  {}\n",
                i18n::tr(Msg::SysGpuIndex, &[("i", &i.to_string())])
            ));
        }
        field_line(&mut out, Msg::SysLabelModel, &gpu.name);
        field_line(&mut out, Msg::SysLabelVendor, &gpu.vendor);
        field_line(&mut out, Msg::SysLabelMemoryKind, gpu.memory_kind.label());
        if let Some(total) = gpu.vram_total_bytes {
            let used = gpu
                .vram_used_bytes
                .map(|u| format!("{} / ", format_bytes(u)))
                .unwrap_or_default();
            field_line(
                &mut out,
                Msg::SysLabelVram,
                &i18n::tr(
                    Msg::SysVramFmt,
                    &[("used", &used), ("total", &format_bytes(total))],
                ),
            );
        }
        if let Some(driver) = &gpu.driver {
            field_line(&mut out, Msg::SysLabelDriver, driver);
        }
    }
    out
}

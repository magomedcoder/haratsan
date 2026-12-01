use crate::format::format_bytes;
use std::path::Path;
use sysinfo::{MemoryRefreshKind, RefreshKind, System};

#[derive(Debug, Clone)]
pub struct OsInfo {
    pub name: String,
    pub version: Option<String>,
    pub long_version: Option<String>,
    pub kernel: Option<String>,
    pub distribution_id: String,
    pub hostname: Option<String>,
    pub uptime_seconds: u64,
    pub load_average: Option<LoadAverage>,
    pub swap_total_bytes: u64,
    pub swap_used_bytes: u64,
    pub transparent_hugepages: Option<String>,
    pub page_size_bytes: Option<u64>,
    pub open_files_limit: Option<(u64, u64)>,
    pub build_target: String,
}

#[derive(Debug, Clone, Copy)]
pub struct LoadAverage {
    pub one: f64,
    pub five: f64,
    pub fifteen: f64,
}

pub fn detect() -> OsInfo {
    let mut sys = System::new_with_specifics(
        RefreshKind::nothing().with_memory(MemoryRefreshKind::everything()),
    );
    sys.refresh_memory();

    OsInfo {
        name: System::name().unwrap_or_else(|| std::env::consts::OS.to_string()),
        version: System::os_version(),
        long_version: System::long_os_version(),
        kernel: System::kernel_version(),
        distribution_id: System::distribution_id(),
        hostname: System::host_name(),
        uptime_seconds: System::uptime(),
        load_average: detect_load_average(),
        swap_total_bytes: sys.total_swap(),
        swap_used_bytes: sys.used_swap(),
        transparent_hugepages: detect_transparent_hugepages(),
        page_size_bytes: detect_page_size(),
        open_files_limit: detect_open_files_limit(),
        build_target: build_target(),
    }
}

fn build_target() -> String {
    let env = match () {
        _ if cfg!(target_env = "gnu") => "-gnu",
        _ if cfg!(target_env = "musl") => "-musl",
        _ if cfg!(target_env = "msvc") => "-msvc",
        _ => "",
    };
    format!("{}-{}{env}", std::env::consts::ARCH, std::env::consts::OS)
}

#[cfg(not(target_os = "windows"))]
fn detect_load_average() -> Option<LoadAverage> {
    let avg = System::load_average();
    Some(LoadAverage {
        one: avg.one,
        five: avg.five,
        fifteen: avg.fifteen,
    })
}

#[cfg(target_os = "windows")]
fn detect_load_average() -> Option<LoadAverage> {
    None
}

#[cfg(unix)]
fn detect_page_size() -> Option<u64> {
    let size = unsafe { libc::sysconf(libc::_SC_PAGESIZE) };
    (size > 0).then_some(size as u64)
}

#[cfg(not(unix))]
fn detect_page_size() -> Option<u64> {
    None
}

#[cfg(unix)]
#[allow(clippy::unnecessary_cast)]
fn detect_open_files_limit() -> Option<(u64, u64)> {
    let mut limit = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    let rc = unsafe { libc::getrlimit(libc::RLIMIT_NOFILE, &mut limit) };
    (rc == 0).then_some((limit.rlim_cur as u64, limit.rlim_max as u64))
}

#[cfg(not(unix))]
fn detect_open_files_limit() -> Option<(u64, u64)> {
    None
}

pub fn open_files_limit() -> Option<(u64, u64)> {
    detect_open_files_limit()
}

#[cfg(target_os = "linux")]
fn detect_transparent_hugepages() -> Option<String> {
    let text = std::fs::read_to_string("/sys/kernel/mm/transparent_hugepage/enabled").ok()?;

    let start = text.find('[')?;
    let end = text[start + 1..].find(']')?;
    Some(text[start + 1..start + 1 + end].to_string())
}

#[cfg(not(target_os = "linux"))]
fn detect_transparent_hugepages() -> Option<String> {
    None
}

#[cfg(unix)]
pub fn available_space(path: &Path) -> Option<u64> {
    use std::os::unix::ffi::OsStrExt;

    let c_path = std::ffi::CString::new(path.as_os_str().as_bytes()).ok()?;
    let mut stat: libc::statvfs = unsafe { std::mem::zeroed() };
    let rc = unsafe { libc::statvfs(c_path.as_ptr(), &mut stat) };
    if rc != 0 {
        return None;
    }
    let block = if stat.f_frsize > 0 {
        stat.f_frsize
    } else {
        stat.f_bsize
    };
    Some(stat.f_bavail as u64 * block as u64)
}

#[cfg(not(unix))]
pub fn available_space(_path: &Path) -> Option<u64> {
    None
}

pub(crate) fn format_section(os: &OsInfo) -> String {
    use super::field_line;
    use crate::i18n::{self, Msg};

    let mut out = format!("{}\n", i18n::t(Msg::SysSectionOs));
    field_line(&mut out, Msg::SysLabelName, &os.name);
    if let Some(version) = &os.version {
        field_line(&mut out, Msg::SysLabelVersion, version);
    }
    if let Some(long_version) = &os.long_version {
        let redundant = os
            .version
            .as_deref()
            .map(|v| long_version == &format!("{} {v}", os.name) || long_version == v)
            .unwrap_or(false)
            || long_version == &os.name;
        if !redundant {
            field_line(&mut out, Msg::SysLabelFullName, long_version);
        }
    }
    if let Some(kernel) = &os.kernel {
        field_line(&mut out, Msg::SysLabelKernel, kernel);
    }
    field_line(&mut out, Msg::SysLabelDistroId, &os.distribution_id);
    if let Some(hostname) = &os.hostname {
        field_line(&mut out, Msg::SysLabelHostname, hostname);
    }
    field_line(
        &mut out,
        Msg::SysLabelUptime,
        &crate::format::format_duration_rough(os.uptime_seconds as f64),
    );
    if let Some(load) = &os.load_average {
        field_line(
            &mut out,
            Msg::SysLabelLoadAverage,
            &format!("{:.2} {:.2} {:.2}", load.one, load.five, load.fifteen),
        );
    }
    if os.swap_total_bytes > 0 {
        field_line(
            &mut out,
            Msg::SysLabelSwap,
            &i18n::tr(
                Msg::SysSwapFmt,
                &[
                    ("used", &format_bytes(os.swap_used_bytes)),
                    ("total", &format_bytes(os.swap_total_bytes)),
                ],
            ),
        );
    }
    if let Some(thp) = &os.transparent_hugepages {
        field_line(&mut out, Msg::SysLabelThp, thp);
    }
    if let Some(page) = os.page_size_bytes {
        field_line(&mut out, Msg::SysLabelPageSize, &format_bytes(page));
    }
    if let Some((soft, hard)) = os.open_files_limit {
        field_line(
            &mut out,
            Msg::SysLabelOpenFiles,
            &i18n::tr(
                Msg::SysOpenFilesFmt,
                &[("soft", &soft.to_string()), ("hard", &hard.to_string())],
            ),
        );
    }
    field_line(&mut out, Msg::SysLabelBuildTarget, &os.build_target);
    out
}

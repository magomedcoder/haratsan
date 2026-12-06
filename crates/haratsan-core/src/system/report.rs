use super::{
    cpu::{self, CpuInfo},
    gpu::{self, GpuInfo},
    os::{self, OsInfo},
    power::{self, PowerInfo},
};

pub fn format_report(os: &OsInfo, cpu: &CpuInfo, gpus: &[GpuInfo], power: &PowerInfo) -> String {
    let mut out = os::format_section(os);
    out.push('\n');
    out.push_str(&cpu::format_section(cpu));
    out.push_str(&power::format_section(power));
    out.push_str(&gpu::format_section(gpus));
    out
}

pub fn detect_and_format() -> String {
    let os = os::detect();
    let cpu = cpu::detect_cpu();
    let gpus = gpu::detect_gpus(cpu.total_memory_bytes);
    let power = power::detect_power();
    format_report(&os, &cpu, &gpus, &power)
}

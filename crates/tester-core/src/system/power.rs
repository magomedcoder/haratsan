use sysinfo::Components;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum PowerSource {
    Mains,
    Battery,
    #[default]
    Unknown,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ThermalInfo {
    pub label: String,
    pub celsius: f32,
    pub critical_celsius: Option<f32>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PowerInfo {
    pub source: PowerSource,
    pub battery_percent: Option<u8>,
    pub thermals: Vec<ThermalInfo>,
}

pub fn detect_power() -> PowerInfo {
    let mut thermals: Vec<ThermalInfo> = Components::new_with_refreshed_list()
        .iter()
        .filter_map(|component| {
            let celsius = component.temperature()?;
            (celsius > 0.0).then(|| ThermalInfo {
                label: component.label().to_string(),
                celsius,
                critical_celsius: component.critical().filter(|c| c.is_finite() && *c > 0.0),
            })
        })
        .collect();
    thermals.sort_by(|a, b| {
        b.celsius
            .partial_cmp(&a.celsius)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    let (source, battery_percent) = detect_battery();
    PowerInfo {
        source,
        battery_percent,
        thermals,
    }
}

#[cfg(target_os = "linux")]
fn detect_battery() -> (PowerSource, Option<u8>) {
    let power_supply = std::path::Path::new("/sys/class/power_supply");
    let Ok(entries) = std::fs::read_dir(power_supply) else {
        return (PowerSource::Unknown, None);
    };
    let mut on_battery = false;
    let mut percent = None;
    for ent in entries.flatten() {
        let path = ent.path();
        let typ = std::fs::read_to_string(path.join("type"))
            .unwrap_or_default()
            .trim()
            .to_string();
        if typ == "Mains" {
            let online = std::fs::read_to_string(path.join("online"))
                .unwrap_or_default()
                .trim()
                == "1";
            if online {
                return (PowerSource::Mains, percent);
            }
        }
        if typ == "Battery" {
            on_battery = true;
            if percent.is_none() {
                percent = std::fs::read_to_string(path.join("capacity"))
                    .ok()
                    .and_then(|s| s.trim().parse().ok());
            }
        }
    }
    if on_battery {
        (PowerSource::Battery, percent)
    } else {
        (PowerSource::Unknown, percent)
    }
}

#[cfg(not(target_os = "linux"))]
fn detect_battery() -> (PowerSource, Option<u8>) {
    (PowerSource::Unknown, None)
}

pub(crate) fn format_section(power: &PowerInfo) -> String {
    use crate::i18n::{self, Msg};
    use super::field_line;

    let mut out = format!("\n{}\n", i18n::t(Msg::SysSectionPower));
    let source = match power.source {
        PowerSource::Mains => i18n::t(Msg::SysPowerMains),
        PowerSource::Battery => i18n::t(Msg::SysPowerBattery),
        PowerSource::Unknown => i18n::t(Msg::SysPowerUnknown),
    };
    field_line(&mut out, Msg::SysLabelSource, source);
    if let Some(pct) = power.battery_percent {
        field_line(&mut out, Msg::SysLabelBattery, &format!("{pct}%"));
    }
    if let Some(warmest) = power.thermals.first() {
        field_line(
            &mut out,
            Msg::SysLabelWarmest,
            &i18n::tr(
                Msg::SysWarmestFmt,
                &[
                    ("temp", &format!("{:.1}", warmest.celsius)),
                    ("label", &warmest.label),
                ],
            ),
        );
    }
    out
}

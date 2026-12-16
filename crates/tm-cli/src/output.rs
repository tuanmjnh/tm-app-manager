use serde::Serialize;
use tm_core::doctor::{CheckStatus, DoctorReport};
use tm_domain::GLOBAL_SETTINGS_SCHEMA_VERSION;
use tm_platform::{NativePlatform, Platform};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VersionInfo {
    pub name: &'static str,
    pub version: &'static str,
    pub core_version: &'static str,
    pub schema_version: u32,
    pub platform: &'static str,
}

impl VersionInfo {
    pub fn current() -> Self {
        Self {
            name: "tm-app",
            version: env!("CARGO_PKG_VERSION"),
            core_version: tm_core::VERSION,
            schema_version: GLOBAL_SETTINGS_SCHEMA_VERSION,
            platform: NativePlatform.name(),
        }
    }
}

pub fn print_version(info: &VersionInfo) {
    println!(
        "{} {} (core {}, schema {}, {})",
        info.name, info.version, info.core_version, info.schema_version, info.platform
    );
}

pub fn print_checks(report: &DoctorReport) {
    let mut failed = 0;
    for check in &report.checks {
        let tag = match check.status {
            CheckStatus::Ok => "ok",
            CheckStatus::Warn => "warn",
            CheckStatus::Fail => {
                failed += 1;
                "fail"
            }
        };
        println!("[{tag:>4}] {:<22} {}", check.name, check.detail);
    }
    if failed == 0 {
        println!(
            "doctor: healthy ({} {}, schema {})",
            report.platform, report.core_version, report.schema_version
        );
    } else {
        println!("doctor: unhealthy ({failed} failed)");
    }
}

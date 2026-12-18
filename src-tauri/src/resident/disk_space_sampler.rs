//! Records the system volume's free space for the overview chart while the
//! application process is alive, including when it only lives in the tray.
use std::{
    sync::Arc,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use mangodisk_core::{CoreError, DiskSpaceHistory, DiskSpaceSample, VolumeInfo};
use mangodisk_platform::{current_platform, Platform};
use tauri::Manager;

const SAMPLE_INTERVAL: Duration = Duration::from_secs(15 * 60);
const FILE_NAME: &str = "disk-space-history.json";

pub fn install(app: &tauri::AppHandle) {
    let opened = app
        .path()
        .app_data_dir()
        .map_err(|error| CoreError::persistence(error.to_string()))
        .and_then(|path| DiskSpaceHistory::open(path.join(FILE_NAME)));
    let history = match opened {
        Ok(history) => Arc::new(history),
        Err(error) => {
            log::warn!(
                "disk_space_history_unavailable outcome=chart_disabled error={}",
                mangodisk_platform::diagnostics::text(&error)
            );
            return;
        }
    };
    app.manage(history.clone());
    // Capacity queries can touch the filesystem, so they never run on the
    // startup path. The loop ends with the process.
    std::thread::spawn(move || {
        let mut failed = false;
        loop {
            match sample(&history) {
                Ok(()) => {
                    if failed {
                        log::info!("disk_space_sample_recovered");
                    }
                    failed = false;
                }
                Err(error) => {
                    if !failed {
                        log::warn!(
                            "disk_space_sample_failed stage=record error={}",
                            mangodisk_platform::diagnostics::text(&error)
                        );
                    }
                    failed = true;
                }
            }
            std::thread::sleep(SAMPLE_INTERVAL);
        }
    });
    log::info!(
        "disk_space_sampler_started interval_seconds={}",
        SAMPLE_INTERVAL.as_secs()
    );
}

fn sample(history: &DiskSpaceHistory) -> Result<(), String> {
    let disk = current_platform()
        .system_volume()
        .map(VolumeInfo::from)
        .map_err(|error| format!("read system volume: {error}"))?;
    let at_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| error.to_string())?
        .as_millis() as u64;
    history
        .record(DiskSpaceSample {
            at_ms,
            volume: disk.mount_point,
            total_bytes: disk.total_bytes,
            free_bytes: disk.available_bytes,
        })
        .map(|_| ())
        .map_err(|error| error.to_string())
}

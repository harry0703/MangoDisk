use std::sync::Arc;

use tauri::Manager;

use mangodisk_core::{DiskSpaceHistory, DiskSpaceSample, VolumeInfo};
use mangodisk_platform::{current_platform, Platform};

use super::error::{run_blocking, CommandResult};

#[tauri::command]
pub async fn get_system_disk(refresh: Option<bool>) -> CommandResult<VolumeInfo> {
    run_blocking("get_system_disk", move || {
        if refresh.unwrap_or(false) {
            mangodisk_platform::system_resources::disk::invalidate_capacity_cache();
        }
        let disk = current_platform().system_volume().map(VolumeInfo::from)?;
        log::info!(
            "system_disk_capacity_read refresh={} total_bytes={} available_bytes={} used_bytes={}",
            refresh.unwrap_or(false),
            disk.total_bytes,
            disk.available_bytes,
            disk.used_bytes
        );
        Ok::<_, mangodisk_platform::PlatformError>(disk)
    })
    .await
}

#[tauri::command]
pub async fn list_disks() -> CommandResult<Vec<VolumeInfo>> {
    run_blocking("list_disks", || {
        current_platform()
            .volumes()
            .map(|volumes| volumes.into_iter().map(VolumeInfo::from).collect())
    })
    .await
}

/// Samples are recorded by the resident sampler; an unavailable history is an empty chart.
#[tauri::command]
pub fn list_disk_space_samples(app: tauri::AppHandle, since_ms: u64) -> Vec<DiskSpaceSample> {
    app.try_state::<Arc<DiskSpaceHistory>>()
        .map(|history| history.list_since(since_ms))
        .unwrap_or_default()
}

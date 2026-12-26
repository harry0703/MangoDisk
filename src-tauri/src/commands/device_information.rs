use mangodisk_platform::device_information::{self, DeviceInformation};

use super::error::{run_blocking_value, CommandResult};

/// Collection may start short-lived system tools, so it never runs on the IPC thread.
#[tauri::command]
pub async fn get_device_information() -> CommandResult<DeviceInformation> {
    run_blocking_value("get_device_information", device_information::read).await
}

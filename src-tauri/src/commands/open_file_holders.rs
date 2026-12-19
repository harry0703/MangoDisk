use mangodisk_core::{OpenFileHolderService, OpenFileHoldersResult};

use super::error::{run_blocking, CommandResult};

#[tauri::command]
pub async fn find_open_file_holders(path: String) -> CommandResult<OpenFileHoldersResult> {
    run_blocking("find_open_file_holders", move || {
        OpenFileHolderService::search(path)
    })
    .await
}

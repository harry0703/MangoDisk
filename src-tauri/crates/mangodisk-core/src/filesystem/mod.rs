pub(crate) mod atomic_replace;
pub(crate) mod exclusion_paths;
mod scan_exclusions;
pub use scan_exclusions::ScanExclusionOptions;
mod directory_selection;
pub(crate) mod metadata;
mod models;
mod open_file_holders;
pub(crate) mod permanent_delete;
#[cfg(windows)]
pub(crate) mod permanent_delete_diagnostics;

pub use directory_selection::{
    DirectorySelectionOutcome, DirectorySelectionService, ResolvedDirectory,
};
pub use models::{
    PermanentDeleteBatchResult, PermanentDeleteCandidate, PermanentDeleteFailure,
    PermanentDeleteFailureDetails, PermanentDeleteFailureReason, PermanentDeleteFailureStage,
    VolumeInfo,
};
pub use open_file_holders::{OpenFileHolder, OpenFileHolderService, OpenFileHoldersResult};

pub mod ai;
mod applications;
mod cleanup;
mod developer_environments;
mod filesystem;
mod history;
pub mod http_client;
mod privacy;
mod reporting;
mod shared;
mod startup;
mod storage;
mod system_capabilities;
pub(crate) mod system_inventory;
mod system_maintenance;
pub mod system_resources;
mod system_settings;

pub const APPLICATION_IDENTIFIER: &str = "app.mangodisk.desktop";

pub use applications::force_quit::{
    execute as force_quit_running_application, ApplicationForceQuitResult,
    ApplicationForceQuitStatus,
};
pub use applications::leftovers::{
    ApplicationLeftoverActionReason, ApplicationLeftoverActionResult,
    ApplicationLeftoverActionStatus, ApplicationLeftoverCandidate, ApplicationLeftoverConfidence,
    ApplicationLeftoverEvidence, ApplicationLeftoverPlan, ApplicationLeftoverPlanItem,
    ApplicationLeftoverResult, ApplicationLeftoverScanResult, ApplicationLeftoverService,
    ApplicationLeftoverSource,
};
pub use applications::process_control::{
    ApplicationCloseBatchResult, ApplicationCloseMode, ApplicationCloseTargetResult,
    ApplicationCloseTargetStatus, ApplicationQuitStatus,
};
pub use applications::quit::request as request_running_application_quit;
pub use applications::uninstall::{
    ApplicationUninstallActionReason, ApplicationUninstallActionResult,
    ApplicationUninstallActionStatus, ApplicationUninstallBatchPlan,
    ApplicationUninstallBatchPreparation, ApplicationUninstallBatchResult,
    ApplicationUninstallBatchSelection, ApplicationUninstallCandidate,
    ApplicationUninstallCapability, ApplicationUninstallCloseRequest,
    ApplicationUninstallComponent, ApplicationUninstallComponentKind,
    ApplicationUninstallComponentSummary, ApplicationUninstallExecutionItemResult,
    ApplicationUninstallExecutionItemStatus, ApplicationUninstallExecutionProgress,
    ApplicationUninstallExecutionStage, ApplicationUninstallIdentity,
    ApplicationUninstallInspection, ApplicationUninstallInstallerKind, ApplicationUninstallPlan,
    ApplicationUninstallPlanItem, ApplicationUninstallPlatform, ApplicationUninstallRecordState,
    ApplicationUninstallResult, ApplicationUninstallRisk, ApplicationUninstallScanResult,
    ApplicationUninstallService,
};
pub use applications::usage::{ApplicationUsagePersistence, ApplicationUsageService};
pub use cleanup::{
    CleanupActionKind, CleanupActionReason, CleanupActionResult, CleanupActionStatus,
    CleanupApplicationCloseIdentity, CleanupApplicationCloseRequest, CleanupApplicationIcon,
    CleanupAutomationProfile, CleanupCategory, CleanupExecutionProgress, CleanupExecutionStage,
    CleanupGroup, CleanupPlan, CleanupRequest, CleanupResult, CleanupScanEngineInfo,
    CleanupScanResult, CleanupSourceBlockReason, CleanupSourceDetail, CleanupSourceSelection,
    CleanupSourceSelectionMode, CustomCleanupModifiedTime, CustomCleanupRule, RiskLevel,
    ScanItemStatus, ScanRuleResult, CLEANUP_AUTOMATION_PROFILE_SCHEMA_VERSION,
    CLEANUP_PLAN_SCHEMA_VERSION, CUSTOM_CLEANUP_RULE_SCHEMA_VERSION,
};
pub use cleanup::{CleanupPlanService, CleanupScanService, CleanupService};
pub use developer_environments::{
    DeveloperEnvironmentService, HomebrewInventory, HomebrewPackage, HomebrewPackageKind,
    HomebrewUninstallOutcome, HomebrewUninstallResult, PythonEnvironment,
    PythonEnvironmentDeleteOutcome, PythonEnvironmentDeleteResult, PythonEnvironmentScan,
};
pub use filesystem::{
    metadata::diagnostic_path, DirectorySelectionOutcome, DirectorySelectionService,
    OpenFileHolder, OpenFileHolderService, OpenFileHoldersResult, PermanentDeleteBatchResult,
    PermanentDeleteCandidate, PermanentDeleteFailure, PermanentDeleteFailureDetails,
    PermanentDeleteFailureReason, PermanentDeleteFailureStage, ResolvedDirectory,
    ScanExclusionOptions, VolumeInfo,
};
pub use history::{
    ApplicationLeftoverOperationDetails, ApplicationUninstallOperationDetails,
    CleanupOperationDetails, DeepCleanupOperationDetails, FileCleanupHistoryItem,
    FileCleanupHistoryItemStatus, FileCleanupOperationDetails, HistoryService, OperationCategory,
    OperationDetails, OperationOutcome, OperationRecord, PrivacyCleanupHistoryItem,
    PrivacyCleanupHistoryItemStatus, PrivacyCleanupOperationDetails, StartupHistoryItem,
    StartupHistoryItemStatus, StartupHistoryState, StartupManagementOperationDetails,
    SystemOptimizationHistoryItem, SystemOptimizationHistoryItemStatus,
    SystemOptimizationOperationDetails, OPERATION_RECORD_SCHEMA_VERSION,
};
pub use mangodisk_platform::{ExcludedNameKind, ScanNameExclusion};
pub use privacy::{
    PrivacyBrowserCloseRequest, PrivacyBrowserCloseRequirement, PrivacyBrowserStatusRequest,
    PrivacyBrowserStatusResult, PrivacyBrowserStatusTarget, PrivacyCapabilityState,
    PrivacyCategory, PrivacyDataKind, PrivacyDetailEntry, PrivacyDetailsPage,
    PrivacyDetailsPresentation, PrivacyDetailsRequest, PrivacyExecutionItemResult,
    PrivacyExecutionItemStatus, PrivacyExecutionPlan, PrivacyExecutionPlanItem,
    PrivacyExecutionProgress, PrivacyExecutionProgressItem, PrivacyExecutionRequest,
    PrivacyExecutionResult, PrivacyExecutionRunRequest, PrivacyExecutionStage, PrivacyImpact,
    PrivacyItem, PrivacyRecommendation, PrivacyScanRequest, PrivacyScanResult, PrivacySensitivity,
    PrivacyService, PrivacySourceCoverage, PrivacyTimeRange, PRIVACY_DETAILS_SCHEMA_VERSION,
    PRIVACY_PLAN_SCHEMA_VERSION, PRIVACY_SCAN_SCHEMA_VERSION,
};
pub use reporting::{
    AnalysisExportFormat, AnalysisExportReceipt, AnalysisReport, BaselineArtifacts,
    BaselineComparisonArtifacts, BaselineComparisonOptions, BenchmarkDatasetArtifacts,
    BenchmarkDatasetOptions, BenchmarkDatasetService, BenchmarkSourceInfo,
    CleanupBaselineComparisonService, CleanupBaselineOptions, CleanupBaselineService,
    EngineBenchmarkArtifacts, EngineBenchmarkComparisonArtifacts, EngineBenchmarkComparisonOptions,
    EngineBenchmarkComparisonService, EngineBenchmarkOptions, EngineBenchmarkService,
};
pub use shared::{
    configure_application_paths, ApplicationPaths, ApplicationRestartGuard, CoreError,
    CoreErrorCode, CoreErrorReason, CoreResult, OperationCancellationToken, ProgressSink,
    TraversalProgress, TraversalStage,
};
pub use startup::{
    StartupAggregateConfiguredState, StartupAggregateControlState, StartupArtifact, StartupCatalog,
    StartupCatalogSummary, StartupChangeFailureReason, StartupChangeItemResult,
    StartupChangeOutcomeStatus, StartupChangePlan, StartupChangePlanItem, StartupChangeResult,
    StartupChangeSelection, StartupChangeSkipReason, StartupChangeSkippedItem,
    StartupChangeWarning, StartupConfiguredState, StartupControlCapability, StartupCoverageReason,
    StartupCoverageStatus, StartupDesiredState, StartupDiagnosticCode, StartupIdentityConfidence,
    StartupOrphanReason, StartupOwnerGroup, StartupRuntimeState, StartupScope, StartupService,
    StartupSourceCoverage, StartupSourceKind, StartupSummarySource, StartupTarget,
    StartupTargetKind, StartupTrigger, StartupTrustState, STARTUP_CATALOG_SCHEMA_VERSION,
    STARTUP_CHANGE_PLAN_SCHEMA_VERSION,
};
pub use storage::analysis::{
    AnalysisCoverage, AnalysisDeleteBatchResult, AnalysisDeleteFailure, AnalysisDeleteResult,
    AnalysisEntrySizeStatus, AnalysisExportRequest, AnalysisRemainderPage,
    AnalysisRemainderRequest, AnalysisResult, AnalysisScanMode, AnalysisService,
    DirectoryEntryInfo, ANALYSIS_SCAN_POLICY_VERSION,
};
pub use storage::disk_space_history::{DiskSpaceHistory, DiskSpaceSample};
pub use storage::duplicates::{
    DuplicateEntryDeletePolicy, DuplicateFileEntry, DuplicateFileService, DuplicateFilesResult,
    DuplicateGroup, DuplicateGroupBatch, DuplicateGroupPage, DuplicateScanLocation,
    DuplicateScanLocationMode,
};
pub use storage::large_files::{
    LargeFileEntry, LargeFileScanMode, LargeFileService, LargeFilesResult,
};
pub use system_maintenance::{
    SystemMaintenanceCatalog, SystemMaintenanceCatalogSummary, SystemMaintenanceCategory,
    SystemMaintenanceExecutionItemResult, SystemMaintenanceExecutionRequest,
    SystemMaintenanceExecutionStatus, SystemMaintenanceFailureReason, SystemMaintenanceItem,
    SystemMaintenanceJob, SystemMaintenanceJobStatus, SystemMaintenanceJobUpdateSink,
    SystemMaintenanceMutationState, SystemMaintenancePlatform, SystemMaintenanceRiskLevel,
    SystemMaintenanceRuntimeState, SystemMaintenanceService, SystemMaintenanceStatus,
    SYSTEM_MAINTENANCE_CATALOG_SCHEMA_VERSION,
};
pub use system_settings::{
    SystemSettingCategory, SystemSettingChangeFailureReason, SystemSettingChangeItemResult,
    SystemSettingChangeOutcomeStatus, SystemSettingChangePlanItem,
    SystemSettingChangeSelectionItem, SystemSettingChangeSkipReason,
    SystemSettingChangeSkippedItem, SystemSettingItem, SystemSettingSelectionKind,
    SystemSettingStatus, SystemSettingTargetState, SystemSettingsCatalog,
    SystemSettingsCatalogSummary, SystemSettingsChangePlan, SystemSettingsChangeResult,
    SystemSettingsChangeSelection, SystemSettingsPlatform, SystemSettingsService,
    SYSTEM_SETTINGS_CATALOG_SCHEMA_VERSION, SYSTEM_SETTINGS_CHANGE_PLAN_SCHEMA_VERSION,
};

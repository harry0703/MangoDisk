mod aggregation;
#[cfg(target_os = "macos")]
mod managed_login_items;
mod models;
mod policy;
mod service;

pub use models::{
    StartupAggregateConfiguredState, StartupAggregateControlState, StartupArtifact, StartupCatalog,
    StartupCatalogSummary, StartupChangeFailureReason, StartupChangeItemResult,
    StartupChangeOutcomeStatus, StartupChangePlan, StartupChangePlanItem, StartupChangeResult,
    StartupChangeSelection, StartupChangeSkipReason, StartupChangeSkippedItem,
    StartupChangeWarning, StartupConfiguredState, StartupControlCapability, StartupCoverageReason,
    StartupCoverageStatus, StartupDesiredState, StartupDiagnosticCode, StartupIdentityConfidence,
    StartupOrphanReason, StartupOwnerGroup, StartupRuntimeState, StartupScope,
    StartupSourceCoverage, StartupSourceKind, StartupSummarySource, StartupTarget,
    StartupTargetKind, StartupTrigger, StartupTrustState, STARTUP_CATALOG_SCHEMA_VERSION,
    STARTUP_CHANGE_PLAN_SCHEMA_VERSION,
};
pub use service::StartupService;

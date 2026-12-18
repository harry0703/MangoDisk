use std::path::Path;

use super::models::StartupOrphanReason;
use mangodisk_platform::{
    PlatformStartupArtifact, PlatformStartupControlCapability, PlatformStartupDiagnosticCode,
    PlatformStartupSourceKind,
};

/// Returns whether the provider can delete this exact startup configuration without deleting the
/// target application. Providers still re-read the item and enforce their source boundary before
/// every mutation.
pub(super) fn supports_removal(artifact: &PlatformStartupArtifact) -> bool {
    match artifact.source_kind {
        PlatformStartupSourceKind::LaunchAgent | PlatformStartupSourceKind::LaunchDaemon => {
            // A stray file is deliberately not a property list, so its diagnostic is the proof that
            // the platform inspected it and allows the same bounded deletion flow.
            (has_extension(artifact, "plist")
                || artifact
                    .diagnostics
                    .contains(&PlatformStartupDiagnosticCode::StrayFile))
                && matches!(
                    artifact.control_capability,
                    PlatformStartupControlCapability::Toggleable
                        | PlatformStartupControlCapability::ElevationRequired
                )
        }
        PlatformStartupSourceKind::RegistryRun => matches!(
            artifact.control_capability,
            PlatformStartupControlCapability::Toggleable
                | PlatformStartupControlCapability::ElevationRequired
                | PlatformStartupControlCapability::RemoveOnly
        ),
        PlatformStartupSourceKind::StartupFolder => {
            has_extension(artifact, "lnk")
                && matches!(
                    artifact.control_capability,
                    PlatformStartupControlCapability::Toggleable
                        | PlatformStartupControlCapability::ElevationRequired
                )
        }
        PlatformStartupSourceKind::ScheduledTask => matches!(
            artifact.control_capability,
            PlatformStartupControlCapability::Toggleable
                | PlatformStartupControlCapability::ElevationRequired
        ),
        PlatformStartupSourceKind::BackgroundTask => {
            artifact.control_capability == PlatformStartupControlCapability::RemoveOnly
                && artifact
                    .diagnostics
                    .contains(&PlatformStartupDiagnosticCode::MissingTarget)
        }
        PlatformStartupSourceKind::AdvancedAutoRun => {
            artifact.control_capability == PlatformStartupControlCapability::RemoveOnly
        }
        _ => false,
    }
}

/// Returns whether a removable startup configuration points to a missing target. This narrower
/// signal powers the leftover filter and bulk cleanup; it does not limit an explicit row deletion.
pub(super) fn is_removable_orphan(artifact: &PlatformStartupArtifact) -> bool {
    let leftover = [
        PlatformStartupDiagnosticCode::MissingTarget,
        PlatformStartupDiagnosticCode::MissingApplication,
        PlatformStartupDiagnosticCode::BrokenLink,
        PlatformStartupDiagnosticCode::StrayFile,
    ]
    .iter()
    .any(|code| artifact.diagnostics.contains(code));
    leftover && supports_removal(artifact)
}

/// Explains why a launchd item is a leftover. Only launchd items carry the typed reason; other
/// providers keep their own missing-target presentation.
pub(super) fn orphan_reason(artifact: &PlatformStartupArtifact) -> Option<StartupOrphanReason> {
    if !matches!(
        artifact.source_kind,
        PlatformStartupSourceKind::LaunchAgent | PlatformStartupSourceKind::LaunchDaemon
    ) {
        return None;
    }
    let has = |code| artifact.diagnostics.contains(&code);
    if has(PlatformStartupDiagnosticCode::BrokenLink) {
        Some(StartupOrphanReason::BrokenPlistLink)
    } else if has(PlatformStartupDiagnosticCode::StrayFile) {
        Some(StartupOrphanReason::StrayFile)
    } else if has(PlatformStartupDiagnosticCode::MissingTarget) {
        Some(StartupOrphanReason::MissingExecutable)
    } else if has(PlatformStartupDiagnosticCode::MissingApplication) {
        Some(StartupOrphanReason::MissingApplication)
    } else {
        None
    }
}

fn has_extension(artifact: &PlatformStartupArtifact, expected: &str) -> bool {
    artifact
        .configuration_path
        .as_deref()
        .and_then(Path::extension)
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| extension.eq_ignore_ascii_case(expected))
}

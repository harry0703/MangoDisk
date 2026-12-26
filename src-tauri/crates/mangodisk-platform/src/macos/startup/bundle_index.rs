use std::{fs, path::PathBuf};

use plist::Dictionary;

use crate::{
    PlatformStartupIdentityConfidence, PlatformStartupOwner, PlatformStartupSummarySource,
};

use super::embedded::{application_roots, bundle_name, read_bundle_metadata, string_value};

#[derive(Debug)]
struct InstalledApplication {
    path: PathBuf,
    bundle_identifier: String,
    name: String,
    version: Option<String>,
}

#[derive(Default)]
pub(super) struct BundleIndex {
    applications: Vec<InstalledApplication>,
}

impl BundleIndex {
    pub(super) fn discover() -> Self {
        let mut applications = Vec::new();
        for (root, system_owned) in application_roots() {
            if system_owned {
                continue;
            }
            let Ok(entries) = fs::read_dir(root) else {
                continue;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                if entry.file_type().is_ok_and(|kind| kind.is_symlink())
                    || !path
                        .extension()
                        .and_then(|extension| extension.to_str())
                        .is_some_and(|extension| extension.eq_ignore_ascii_case("app"))
                {
                    continue;
                }
                let Some(metadata) = read_bundle_metadata(&path) else {
                    continue;
                };
                let Some(application) = application_from_metadata(path, &metadata) else {
                    continue;
                };
                applications.push(application);
            }
        }
        log::debug!(
            "startup_bundle_index_ready application_count={}",
            applications.len()
        );
        Self { applications }
    }

    /// Returns whether an application with this bundle identifier is installed anywhere
    /// LaunchServices knows about. The scan-scoped index only covers the standard application
    /// folders, so a miss alone would wrongly orphan updaters whose app lives elsewhere (for
    /// example under `/Library/Application Support`).
    pub(super) fn has_application(&self, bundle_identifier: &str) -> bool {
        self.applications
            .iter()
            .any(|application| application.bundle_identifier == bundle_identifier)
            || launch_services_has_application(bundle_identifier)
    }

    pub(super) fn resolve_owner(
        &self,
        label: Option<&str>,
        _target_team_id: Option<&str>,
    ) -> Option<PlatformStartupOwner> {
        let label = label?;
        // Discovery already creates a scan-scoped snapshot from live directory entries. Avoid
        // re-reading every bundle for every launchd job; the next scan will reflect later changes.
        let candidates: Vec<_> = self.applications.iter().collect();
        let (application, score) = unique_best_match(label, &candidates)?;
        let confidence = if score >= 100 {
            PlatformStartupIdentityConfidence::Exact
        } else {
            PlatformStartupIdentityConfidence::Strong
        };
        Some(owner(application, confidence))
    }
}

fn launch_services_has_application(bundle_identifier: &str) -> bool {
    use objc2_app_kit::NSWorkspace;
    use objc2_foundation::NSString;

    let identifier = NSString::from_str(bundle_identifier);
    NSWorkspace::sharedWorkspace()
        .URLForApplicationWithBundleIdentifier(&identifier)
        .and_then(|url| url.path())
        // LaunchServices can keep a registration for a bundle that was deleted without an
        // uninstaller; only a bundle that still exists proves the application is installed.
        .is_some_and(|path| std::path::Path::new(&path.to_string()).exists())
}

fn application_from_metadata(path: PathBuf, metadata: &Dictionary) -> Option<InstalledApplication> {
    let bundle_identifier = string_value(metadata, "CFBundleIdentifier")?;
    let name = bundle_name(metadata).or_else(|| {
        path.file_stem()
            .map(|value| value.to_string_lossy().into_owned())
    })?;
    Some(InstalledApplication {
        path,
        bundle_identifier,
        name,
        version: string_value(metadata, "CFBundleShortVersionString"),
    })
}

fn unique_best_match<'a>(
    label: &str,
    candidates: &[&'a InstalledApplication],
) -> Option<(&'a InstalledApplication, u16)> {
    let mut scored: Vec<_> = candidates
        .iter()
        .filter_map(|application| {
            let score = match_score(label, application);
            (score >= 60).then_some((*application, score))
        })
        .collect();
    scored.sort_by_key(|(_, score)| std::cmp::Reverse(*score));
    let best = *scored.first()?;
    if scored.get(1).is_some_and(|(_, score)| *score == best.1) {
        return None;
    }
    Some(best)
}

fn match_score(label: &str, application: &InstalledApplication) -> u16 {
    // Launchd labels are identifiers, not free text. Substring matching would
    // attribute an unrelated "mangodiskfixture" job to the "mangodisk" app.
    let tokens = |value: &str| {
        value
            .split(|character: char| !character.is_ascii_alphanumeric())
            .filter(|token| !token.is_empty())
            .map(normalize)
            .collect::<Vec<_>>()
    };
    let label_tokens = tokens(label);
    let bundle_tokens = tokens(&application.bundle_identifier);
    if !bundle_tokens.is_empty()
        && bundle_tokens.iter().map(String::len).sum::<usize>() >= 8
        && label_tokens
            .windows(bundle_tokens.len())
            .any(|window| window == bundle_tokens)
    {
        return 100;
    }
    bundle_tokens
        .iter()
        .filter(|token| token.len() >= 5 && label_tokens.contains(token))
        .map(|_| 70)
        .max()
        .unwrap_or(0)
}

fn normalize(value: &str) -> String {
    value
        .chars()
        .filter(|character| character.is_ascii_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

fn owner(
    application: &InstalledApplication,
    confidence: PlatformStartupIdentityConfidence,
) -> PlatformStartupOwner {
    PlatformStartupOwner {
        identity_key: Some(format!("bundle:{}", application.bundle_identifier)),
        name: Some(application.name.clone()),
        publisher: None,
        summary: None,
        summary_source: PlatformStartupSummarySource::BundleMetadata,
        version: application.version.clone(),
        icon_path: Some(application.path.clone()),
        confidence,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn application(bundle_identifier: &str, name: &str) -> InstalledApplication {
        InstalledApplication {
            path: PathBuf::from("/Applications/Fixture.app"),
            bundle_identifier: bundle_identifier.to_owned(),
            name: name.to_owned(),
            version: None,
        }
    }

    #[test]
    fn exact_bundle_identity_has_the_highest_score() {
        let application = application("com.macpaw.CleanMyMac5", "CleanMyMac");

        assert_eq!(
            match_score("com.macpaw.CleanMyMac5.Updater", &application),
            100
        );
    }

    #[test]
    fn distinctive_product_tokens_match_helper_labels() {
        let application = application("org.wireshark.Wireshark", "Wireshark");

        assert_eq!(match_score("org.wireshark.ChmodBPF", &application), 70);
    }

    #[test]
    fn similar_identifier_substrings_do_not_claim_an_unrelated_job() {
        let application = application("app.mangodisk.desktop", "MangoDisk");
        assert_eq!(
            match_score("org.example.mangodiskvmfixture.orphan-agent", &application),
            0
        );
        assert_eq!(match_score("appmangodiskdesktop.helper", &application), 0);
        assert_eq!(
            match_score("app.mangodisk.desktop.helper", &application),
            100
        );
    }

    #[test]
    fn short_generic_tokens_do_not_create_owner_matches() {
        let application = application("com.example.Open", "Open");

        assert_eq!(match_score("homebrew.mxcl.openresty", &application), 0);
    }

    #[test]
    fn display_name_words_do_not_associate_unrelated_applications() {
        let application = application("com.tencent.cleanwechat", "Clean My WeChat");

        assert_eq!(
            match_score("com.macpaw.CleanMyMac5.Updater", &application),
            0
        );
    }
}

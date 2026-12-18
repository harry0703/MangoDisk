//! Free-space history of the system volume. The history is derived telemetry:
//! an unreadable, oversized or incompatible file is rebuilt instead of blocking
//! the application, unlike user-authored cleanup history.

use std::{
    fs::{self, File},
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::Mutex,
};

use serde::{Deserialize, Serialize};

use crate::{CoreError, CoreResult};

const SCHEMA_VERSION: u32 = 1;
const MAX_FILE_BYTES: u64 = 2 * 1024 * 1024;
const MAX_VOLUME_BYTES: usize = 512;
const MAX_TIMESTAMP_MS: u64 = 253_402_300_799_999;

pub const DISK_SPACE_RETENTION_MS: u64 = 90 * 24 * 60 * 60 * 1000;
/// A stable disk is still sampled hourly so the chart keeps a continuous line.
pub const DISK_SPACE_MAX_QUIET_INTERVAL_MS: u64 = 60 * 60 * 1000;
/// Hourly samples for 90 days need about 2,200 entries; the cap leaves room for
/// bursts of changes while keeping the file far below `MAX_FILE_BYTES`.
const MAX_SAMPLES: usize = 10_000;
/// Smaller fluctuations are indistinguishable from background noise.
const MIN_CHANGE_RATIO: f64 = 0.001;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DiskSpaceSample {
    pub at_ms: u64,
    pub volume: String,
    pub total_bytes: u64,
    pub free_bytes: u64,
}

impl DiskSpaceSample {
    fn is_valid(&self) -> bool {
        self.at_ms > 0
            && self.at_ms <= MAX_TIMESTAMP_MS
            && !self.volume.is_empty()
            && self.volume.len() <= MAX_VOLUME_BYTES
            && !self.volume.chars().any(char::is_control)
            && self.total_bytes > 0
            && self.free_bytes <= self.total_bytes
    }
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Document {
    schema_version: u32,
    samples: Vec<DiskSpaceSample>,
}

/// Decides whether a new observation adds information to the history. A sample
/// is skipped only when the value barely moved and the previous sample is recent.
pub fn should_record(last: Option<&DiskSpaceSample>, candidate: &DiskSpaceSample) -> bool {
    if !candidate.is_valid() {
        return false;
    }
    let Some(last) = last else {
        return true;
    };
    // Samples stay ordered by time; a clock that moved backwards is not recorded.
    if candidate.at_ms < last.at_ms {
        return false;
    }
    if candidate.volume != last.volume || candidate.total_bytes != last.total_bytes {
        return true;
    }
    if candidate.at_ms - last.at_ms >= DISK_SPACE_MAX_QUIET_INTERVAL_MS {
        return true;
    }
    let change = candidate.free_bytes.abs_diff(last.free_bytes) as f64;
    change / candidate.total_bytes as f64 >= MIN_CHANGE_RATIO
}

/// Drops samples older than the retention window, then the oldest samples above the cap.
pub fn prune(samples: &mut Vec<DiskSpaceSample>, now_ms: u64) {
    let cutoff = now_ms.saturating_sub(DISK_SPACE_RETENTION_MS);
    samples.retain(|sample| sample.at_ms >= cutoff);
    if samples.len() > MAX_SAMPLES {
        samples.drain(..samples.len() - MAX_SAMPLES);
    }
}

pub fn samples_since(samples: &[DiskSpaceSample], since_ms: u64) -> Vec<DiskSpaceSample> {
    let start = samples.partition_point(|sample| sample.at_ms < since_ms);
    samples[start..].to_vec()
}

/// File-backed history. Each accepted sample rewrites the whole file; at most a
/// few dozen samples are accepted per day, so incremental writes are not needed.
pub struct DiskSpaceHistory {
    path: PathBuf,
    samples: Mutex<Vec<DiskSpaceSample>>,
}

impl DiskSpaceHistory {
    pub fn open(path: PathBuf) -> CoreResult<Self> {
        let parent = path
            .parent()
            .ok_or_else(|| CoreError::invalid_input("disk space history path has no parent"))?;
        fs::create_dir_all(parent).map_err(|error| failure(&path, "create_directory", error))?;
        let samples = match read_samples(&path) {
            Ok(samples) => samples,
            Err(error) => {
                log::warn!(
                    "disk_space_history_rebuilt path={} outcome=empty_history error={error}",
                    path.display()
                );
                Vec::new()
            }
        };
        Ok(Self {
            path,
            samples: Mutex::new(samples),
        })
    }

    /// Returns whether the sample was added and persisted.
    pub fn record(&self, sample: DiskSpaceSample) -> CoreResult<bool> {
        let mut samples = self
            .samples
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        if !should_record(samples.last(), &sample) {
            return Ok(false);
        }
        let now_ms = sample.at_ms;
        let mut next = samples.clone();
        next.push(sample);
        prune(&mut next, now_ms);
        // Memory changes only after the file has been replaced successfully.
        write_samples(&self.path, &next)?;
        *samples = next;
        Ok(true)
    }

    pub fn list_since(&self, since_ms: u64) -> Vec<DiskSpaceSample> {
        samples_since(
            &self
                .samples
                .lock()
                .unwrap_or_else(|error| error.into_inner()),
            since_ms,
        )
    }
}

fn read_samples(path: &Path) -> Result<Vec<DiskSpaceSample>, String> {
    let file = match File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(format!("stage=open {error}")),
    };
    let mut bytes = Vec::new();
    file.take(MAX_FILE_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| format!("stage=read {error}"))?;
    if bytes.len() as u64 > MAX_FILE_BYTES {
        return Err("stage=read history exceeds size limit".into());
    }
    let document: Document =
        serde_json::from_slice(&bytes).map_err(|error| format!("stage=decode {error}"))?;
    if document.schema_version != SCHEMA_VERSION {
        return Err(format!(
            "stage=validate unsupported schema_version={}",
            document.schema_version
        ));
    }
    let ordered = document
        .samples
        .windows(2)
        .all(|pair| pair[0].at_ms <= pair[1].at_ms);
    if !ordered || document.samples.iter().any(|sample| !sample.is_valid()) {
        return Err("stage=validate invalid or unordered samples".into());
    }
    Ok(document.samples)
}

fn write_samples(path: &Path, samples: &[DiskSpaceSample]) -> CoreResult<()> {
    let parent = path.parent().expect("validated history directory");
    let mut temporary = tempfile::NamedTempFile::new_in(parent)
        .map_err(|error| failure(path, "create_temporary", error))?;
    serde_json::to_writer(
        &mut temporary,
        &Document {
            schema_version: SCHEMA_VERSION,
            samples: samples.to_vec(),
        },
    )
    .map_err(|error| failure(path, "encode", error))?;
    temporary
        .flush()
        .and_then(|()| temporary.as_file().sync_all())
        .map_err(|error| failure(path, "sync", error))?;
    temporary
        .persist(path)
        .map(|_| ())
        .map_err(|error| failure(path, "replace", error.error))
}

fn failure(path: &Path, stage: &str, error: impl std::fmt::Display) -> CoreError {
    CoreError::persistence(format!(
        "disk space history stage={stage} path={} error={error}",
        path.display()
    ))
}

#[cfg(test)]
#[path = "disk_space_history_tests.rs"]
mod tests;

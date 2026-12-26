use super::*;

const GB: u64 = 1_000_000_000;
const HOUR_MS: u64 = 60 * 60 * 1000;
const START_MS: u64 = 1_800_000_000_000;

fn sample(at_ms: u64, free_bytes: u64) -> DiskSpaceSample {
    DiskSpaceSample {
        at_ms,
        volume: "/".into(),
        total_bytes: 1000 * GB,
        free_bytes,
    }
}

#[test]
fn first_valid_sample_is_always_recorded() {
    assert!(should_record(None, &sample(START_MS, 100 * GB)));
    assert!(!should_record(
        None,
        &DiskSpaceSample {
            free_bytes: 2000 * GB,
            ..sample(START_MS, 0)
        }
    ));
    assert!(!should_record(
        None,
        &DiskSpaceSample {
            volume: String::new(),
            ..sample(START_MS, GB)
        }
    ));
}

#[test]
fn small_recent_change_is_skipped() {
    let last = sample(START_MS, 500 * GB);
    // 0.05% of 1,000 GB is 0.5 GB.
    assert!(!should_record(
        Some(&last),
        &sample(START_MS + 15 * 60 * 1000, 500 * GB - GB / 2)
    ));
}

#[test]
fn change_of_a_tenth_of_a_percent_or_more_is_recorded() {
    let last = sample(START_MS, 500 * GB);
    assert!(should_record(
        Some(&last),
        &sample(START_MS + 15 * 60 * 1000, 500 * GB - GB)
    ));
    assert!(should_record(
        Some(&last),
        &sample(START_MS + 15 * 60 * 1000, 500 * GB + 2 * GB)
    ));
}

#[test]
fn stable_value_is_recorded_after_an_hour() {
    let last = sample(START_MS, 500 * GB);
    assert!(!should_record(
        Some(&last),
        &sample(START_MS + HOUR_MS - 1, 500 * GB)
    ));
    assert!(should_record(
        Some(&last),
        &sample(START_MS + HOUR_MS, 500 * GB)
    ));
}

#[test]
fn volume_or_capacity_change_is_recorded_and_clock_reversal_is_not() {
    let last = sample(START_MS, 500 * GB);
    let other_volume = DiskSpaceSample {
        volume: "/Volumes/Data".into(),
        ..sample(START_MS + 1000, 500 * GB)
    };
    assert!(should_record(Some(&last), &other_volume));
    let resized = DiskSpaceSample {
        total_bytes: 2000 * GB,
        ..sample(START_MS + 1000, 500 * GB)
    };
    assert!(should_record(Some(&last), &resized));
    assert!(!should_record(Some(&last), &sample(START_MS - 1, GB)));
}

#[test]
fn prune_drops_expired_samples_and_caps_the_oldest() {
    let now = START_MS + DISK_SPACE_RETENTION_MS;
    let mut samples = vec![
        sample(START_MS - 1, GB),
        sample(START_MS, GB),
        sample(now, GB),
    ];
    prune(&mut samples, now);
    assert_eq!(
        samples.iter().map(|value| value.at_ms).collect::<Vec<_>>(),
        vec![START_MS, now]
    );

    let mut many = (0..MAX_SAMPLES as u64 + 5)
        .map(|index| sample(now - 1_000_000 + index, GB))
        .collect::<Vec<_>>();
    prune(&mut many, now);
    assert_eq!(many.len(), MAX_SAMPLES);
    assert_eq!(many[0].at_ms, now - 1_000_000 + 5);
}

#[test]
fn samples_since_returns_the_inclusive_tail() {
    let samples = vec![
        sample(START_MS, GB),
        sample(START_MS + 10, GB),
        sample(START_MS + 20, GB),
    ];
    assert_eq!(samples_since(&samples, START_MS + 10).len(), 2);
    assert_eq!(samples_since(&samples, START_MS + 21).len(), 0);
    assert_eq!(samples_since(&samples, 0).len(), 3);
}

#[test]
fn history_persists_samples_and_skips_redundant_ones() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("disk-space-history.json");
    let history = DiskSpaceHistory::open(path.clone()).unwrap();
    assert!(history.record(sample(START_MS, 500 * GB)).unwrap());
    assert!(!history
        .record(sample(START_MS + 1000, 500 * GB - GB / 4))
        .unwrap());
    assert!(history
        .record(sample(START_MS + HOUR_MS, 400 * GB))
        .unwrap());

    let reopened = DiskSpaceHistory::open(path).unwrap();
    assert_eq!(reopened.list_since(0).len(), 2);
    assert_eq!(reopened.list_since(START_MS + 1).len(), 1);
}

#[test]
fn unreadable_history_is_rebuilt_empty() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("disk-space-history.json");
    fs::write(&path, b"{\"schemaVersion\":99,\"samples\":[]}").unwrap();
    let history = DiskSpaceHistory::open(path.clone()).unwrap();
    assert!(history.list_since(0).is_empty());
    assert!(history.record(sample(START_MS, GB)).unwrap());

    fs::write(&path, b"not json").unwrap();
    assert!(DiskSpaceHistory::open(path)
        .unwrap()
        .list_since(0)
        .is_empty());
}

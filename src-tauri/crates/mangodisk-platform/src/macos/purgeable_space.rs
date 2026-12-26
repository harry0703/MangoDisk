use std::path::Path;

use objc2::{
    msg_send,
    rc::{autoreleasepool, Retained},
    runtime::AnyObject,
};
use objc2_foundation::{
    NSArray, NSString, NSURLResourceKey, NSURLVolumeAvailableCapacityForImportantUsageKey,
    NSURLVolumeAvailableCapacityKey, NSURL,
};

/// Space macOS can reclaim on demand (for example thinned local snapshots), measured as the gap
/// between Finder-style "available for important usage" and plain available capacity.
///
/// Returns `None` when either value is unavailable. The figure covers all purgeable data on the
/// volume, not one snapshot, so callers must present it as an estimate.
pub fn macos_volume_purgeable_bytes(path: &Path) -> Option<u64> {
    autoreleasepool(|_| {
        let path = NSString::from_str(path.to_str()?);
        let url = NSURL::fileURLWithPath(&path);
        let important_key = unsafe { NSURLVolumeAvailableCapacityForImportantUsageKey };
        let plain_key = unsafe { NSURLVolumeAvailableCapacityKey };
        let keys = NSArray::<NSURLResourceKey>::from_slice(&[important_key, plain_key]);
        let values = url.resourceValuesForKeys_error(&keys).ok()?;
        let important = number_value(values.objectForKey(important_key)?)?;
        let plain = number_value(values.objectForKey(plain_key)?)?;
        Some(purgeable_from_capacities(important, plain))
    })
}

fn number_value(value: Retained<AnyObject>) -> Option<i64> {
    // Both keys are documented as NSNumber; reject anything that does not answer the selector.
    let responds: bool =
        unsafe { msg_send![&*value, respondsToSelector: objc2::sel!(longLongValue)] };
    responds.then(|| unsafe { msg_send![&*value, longLongValue] })
}

fn purgeable_from_capacities(important_usage: i64, plain: i64) -> u64 {
    u64::try_from(important_usage.saturating_sub(plain)).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn negative_or_zero_gap_is_not_purgeable() {
        assert_eq!(purgeable_from_capacities(100, 100), 0);
        assert_eq!(purgeable_from_capacities(90, 100), 0);
        assert_eq!(purgeable_from_capacities(300, 100), 200);
    }

    #[test]
    #[ignore = "reads the host root volume"]
    fn host_root_volume_reports_a_value() {
        println!(
            "purgeable={:?}",
            macos_volume_purgeable_bytes(Path::new("/"))
        );
        assert!(macos_volume_purgeable_bytes(Path::new("/")).is_some());
    }
}

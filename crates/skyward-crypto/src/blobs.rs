//! Which blob a user's secret is kept behind, and the handle of the one
//! beside it.
//!
//! A phone writes one blob for each token some part of it was given to reach
//! a user's secret with, so a user may have more than one: a pair whose
//! handles differ by one, one bound to a weaver's slot and one bound to plain
//! bytes, and HyperOS keeps a second one for a while after the owner changes
//! the screen lock with a fingerprint enrolled. Which of them the user's
//! current credential opens is the phone's own business and it writes that
//! down; this reads it rather than guesses, and where the phone records none
//! it looks for the one bound to bytes a recovery can reach.

use anyhow::{bail, Result};
use std::path::Path;

/// How many hex digits a handle is written with.
const HANDLE_DIGITS: usize = 16;

/// The handle next to `id` by `step`, as the phone writes them.
///
/// Handles are `u64` in hex, so one with its top bit set reads as a negative
/// number if parsed into `i64` and its sibling would never be found: a
/// six-digit PIN drew such a handle once and the fallback silently did
/// nothing.
pub fn sibling(id: &str, step: i64) -> Option<String> {
    let number = u64::from_str_radix(id, 16).ok()?;
    Some(format!("{:0width$x}", number.wrapping_add_signed(step), width = HANDLE_DIGITS))
}

/// Whether a blob bound to plain bytes has both of what it needs beside it.
fn keeps_bytes(dir: &Path, id: &str) -> bool {
    dir.join(format!("{id}.secdis")).is_file() && dir.join(format!("{id}.pwd")).is_file()
}

/// Whether a blob is bound to one of the weaver's slots.
fn keeps_a_slot(dir: &Path, id: &str) -> bool {
    dir.join(format!("{id}.weaver")).is_file()
}

/// Which blob a user's credential opens: the one the phone records, else the
/// only one there, else the one bound to plain bytes.
///
/// `weaver_first` says whether a slot-bound blob is preferred when the phone
/// has a weaver the recovery can drive. A recorded blob that is not in `dir`
/// is an error rather than a guess: the phone would be naming a blob that is
/// not there.
pub fn choose(dir: &Path, ids: &[String], recorded: Option<&str>, weaver_first: bool) -> Result<String> {
    if let Some(recorded) = recorded {
        if !ids.iter().any(|id| id == recorded) {
            bail!(
                "{} holds {} of the user's blobs, and the phone records the one their credential opens as {recorded}, which is not among them",
                dir.display(),
                ids.len()
            );
        }
        return Ok(recorded.to_string());
    }
    match ids {
        [only] => return Ok(only.clone()),
        [] => bail!("{} holds none of the user's blobs", dir.display()),
        _ => {}
    }
    let by_bytes = ids.iter().find(|id| keeps_bytes(dir, id));
    let by_slot = ids.iter().find(|id| keeps_a_slot(dir, id));
    let picked = match weaver_first {
        true => by_slot.or(by_bytes),
        false => by_bytes.or(by_slot),
    };
    match picked {
        Some(id) => Ok(id.clone()),
        None => bail!(
            "{} holds {} of the user's blobs and none of them is bound to bytes the recovery can reach",
            dir.display(),
            ids.len()
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_handle_steps_the_way_the_phone_writes_them() {
        assert_eq!(sibling("60d89a53c11d1db6", 1).as_deref(), Some("60d89a53c11d1db7"));
        assert_eq!(sibling("60d89a53c11d1db7", -1).as_deref(), Some("60d89a53c11d1db6"));
        // A handle with its top bit set still steps; i64 would overflow here.
        assert_eq!(sibling("de66358d00000001", 1).as_deref(), Some("de66358d00000002"));
        assert_eq!(sibling("de66358d00000000", -1).as_deref(), Some("de66358cffffffff"));
        assert_eq!(sibling("not a handle", 1), None);
    }

    #[test]
    fn the_recorded_blob_is_the_one_taken() {
        let dir = std::env::temp_dir().join(format!("skyward-blobs-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let ids = vec!["aa".to_string(), "ab".to_string()];
        assert_eq!(choose(&dir, &ids, Some("ab"), false).unwrap(), "ab");
        assert!(choose(&dir, &ids, Some("ac"), false).is_err());
        assert_eq!(choose(&dir, &["only".to_string()], None, false).unwrap(), "only");
        assert!(choose(&dir, &[], None, false).is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_blob_bound_to_bytes_is_taken_where_the_phone_records_none() {
        let dir = std::env::temp_dir().join(format!("skyward-blobs-pick-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("b1.weaver"), b"1 0 0 0 2").unwrap();
        std::fs::write(dir.join("b2.secdis"), b"bytes").unwrap();
        std::fs::write(dir.join("b2.pwd"), b"3").unwrap();
        let ids = vec!["b1".to_string(), "b2".to_string()];
        assert_eq!(choose(&dir, &ids, None, false).unwrap(), "b2", "bytes win when the weaver is not trusted");
        assert_eq!(choose(&dir, &ids, None, true).unwrap(), "b1", "the slot wins when it is");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}

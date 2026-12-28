//! The screen lock a user chose to have kept, so that the data partition
//! opens as the recovery starts rather than waiting for it to be typed.
//!
//! It is kept where the recovery keeps its own settings, readable by root
//! alone. A factory reset formats that partition, and so does the way out of
//! the decrypt page that forgets it.

use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Nonce};
use anyhow::{Context, Result};
use sha2::{Digest, Sha256};
use std::io::Read;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

/// 落盘的口令是**加过密的**：密钥由这台手机自己的序列号派生，文件被拷到别的
/// 机器上就解不开。原来是裸字节，谁拿到 root 谁就读走了锁屏密码（2026-12-02
/// 照 skyward-zeus 的做法改的）。
const SEAL_VERSION: u8 = 1;
const NONCE_BYTES: usize = 12;
const TAG_BYTES: usize = 16;

fn key() -> [u8; 32] {
    let serial = skyward_sys::prop("ro.serialno").unwrap_or_default();
    let mut hash = Sha256::new();
    hash.update(b"skyward kept screen lock, v1");
    hash.update(serial.as_bytes());
    hash.finalize().into()
}

fn seal(plain: &[u8]) -> Result<Vec<u8>> {
    let cipher = Aes256Gcm::new_from_slice(&key()).context("make the cipher")?;
    let mut nonce = [0u8; NONCE_BYTES];
    std::fs::File::open("/dev/urandom").context("open /dev/urandom")?.read_exact(&mut nonce).context("read a nonce")?;
    let body = cipher.encrypt(Nonce::from_slice(&nonce), plain).map_err(|e| anyhow::anyhow!("seal the screen lock: {e}"))?;
    let mut out = Vec::with_capacity(1 + NONCE_BYTES + body.len());
    out.push(SEAL_VERSION);
    out.extend_from_slice(&nonce);
    out.extend_from_slice(&body);
    Ok(out)
}

/// 打开一个加过密的。打不开就返回 `None` —— 换过机器、或者是很久以前存的那份
/// 裸字节（旧的格式）。
fn unseal(sealed: &[u8]) -> Option<Vec<u8>> {
    if sealed.len() < 1 + NONCE_BYTES + TAG_BYTES || sealed[0] != SEAL_VERSION {
        return None;
    }
    let cipher = Aes256Gcm::new_from_slice(&key()).ok()?;
    let (nonce, body) = sealed[1..].split_at(NONCE_BYTES);
    cipher.decrypt(Nonce::from_slice(nonce), body).ok()
}

/// The partition the file is on. The recovery mounts it read-only, as the
/// phone's own recovery does, so it is made writable for as long as this
/// takes and then read-only again.
const METADATA: &str = "/metadata";

/// Where it is kept: beside the recovery's own settings.
pub const FILE: &str = "/metadata/skyward/credential";

/// The screen lock kept from before, where one was kept.
///
/// /metadata is not mounted yet when the pages are built -- the recovery mounts
/// it read-only for the moment it takes to read its settings, and takes it away
/// again -- so it is mounted here the same way. Read without that, the file is
/// never found and the partition waits to be typed every start (2026-11-15).
pub fn read() -> Option<Vec<u8>> {
    let at = Path::new(METADATA);
    let mounted = skyward_block::mount::is_mount_point(at).unwrap_or(false);
    if !mounted && skyward_block::mount::mount_ro(&Path::new(skyward_block::BY_NAME).join("metadata"), at).is_err() {
        return None;
    }
    let raw = std::fs::read(FILE).ok().filter(|kept| !kept.is_empty());
    if !mounted {
        let _ = skyward_block::mount::umount(at);
    }
    let raw = raw?;
    match unseal(&raw) {
        Some(plain) => Some(plain),
        None => {
            // 旧的裸字节（或者序列号变过）：当明文用，并换成加密的那份。
            let _ = write(&raw);
            Some(raw)
        }
    }
}

/// Whether this failure is the first to be told to the kernel log: the same
/// write is tried at every start, and the line is worth one entry, not one
/// per start.
fn first_note(seen: &std::sync::atomic::AtomicBool) -> bool {
    !seen.swap(true, std::sync::atomic::Ordering::Relaxed)
}

static NOTED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Do `work` with the partition writable, and read-only again afterwards.
/// Where `/metadata` is not mounted yet it is mounted read-only and made
/// writable for as long as this takes, as reading the settings does; where
/// it cannot be made writable, the failure is told to the kernel log once.
fn writable<T>(work: impl FnOnce() -> Result<T>) -> Result<T> {
    let at = Path::new(METADATA);
    let mounted = skyward_block::mount::is_mount_point(at)?;
    if mounted {
        skyward_block::mount::remount_writable(at, true).context("make /metadata writable")?;
    } else {
        skyward_block::mount::mount_ro(&Path::new(skyward_block::BY_NAME).join("metadata"), at)
            .context("mount /metadata to keep the screen lock")?;
        if let Err(e) = skyward_block::mount::remount_writable(at, true) {
            let _ = skyward_block::mount::umount(at);
            return Err(e).context("make /metadata writable to keep the screen lock");
        }
    }
    let done = work();
    if mounted {
        let _ = skyward_block::mount::remount_writable(at, false);
    } else {
        let _ = skyward_block::mount::umount(at);
    }
    if let Err(e) = &done
        && first_note(&NOTED)
    {
        let _ = skyward_sys::kmsg(&format!("the screen lock was not kept: {e:#}"));
    }
    done
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_screen_lock_that_will_not_be_kept_is_noted_once() {
        let seen = std::sync::atomic::AtomicBool::new(false);
        assert!(first_note(&seen));
        assert!(!first_note(&seen), "the same failure at the next start is not told again");
        assert!(!first_note(&seen));
    }
}

/// Keep `credential` for the starts that follow.
pub fn write(credential: &[u8]) -> Result<()> {
    writable(|| {
    let at = Path::new(FILE);
    if let Some(dir) = at.parent() {
        std::fs::create_dir_all(dir).with_context(|| format!("make {}", dir.display()))?;
    }
    let sealed = seal(credential)?;
    std::fs::write(at, sealed).with_context(|| format!("write {}", at.display()))?;
    std::fs::set_permissions(at, std::fs::Permissions::from_mode(0o600))
        .with_context(|| format!("keep {} to root alone", at.display()))?;
    Ok(())
    })
}

/// Forget the screen lock kept from before, if there is one.
pub fn forget() -> Result<()> {
    writable(|| match std::fs::remove_file(FILE) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e).with_context(|| format!("remove {FILE}")),
    })
}

/// Where the mark that the switch was turned off lies: a phone that has one
/// keeps no lock, and keeps none at the next start either.
pub const OPTED_OUT: &str = "/metadata/skyward/no-remember";

/// Leave the mark that the switch was turned off.
pub fn opt_out() -> std::io::Result<()> {
    let _ = skyward_block::mount::remount_writable(std::path::Path::new("/metadata"), true);
    let written = std::fs::write(OPTED_OUT, b"");
    let _ = skyward_block::mount::remount_writable(std::path::Path::new("/metadata"), false);
    written
}

/// Take the mark away: the switch was turned on.
pub fn opt_in() -> std::io::Result<()> {
    let _ = skyward_block::mount::remount_writable(std::path::Path::new("/metadata"), true);
    let taken = std::fs::remove_file(OPTED_OUT).or_else(|e| if e.kind() == std::io::ErrorKind::NotFound { Ok(()) } else { Err(e) });
    let _ = skyward_block::mount::remount_writable(std::path::Path::new("/metadata"), false);
    taken
}

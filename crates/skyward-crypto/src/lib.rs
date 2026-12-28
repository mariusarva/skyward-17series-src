pub mod blobs;
pub mod encryption;
pub mod fscrypt;
pub mod gatekeeper;
pub mod keystore;
pub mod keystore2;
pub mod locksettings;
pub mod refused;
pub mod seal;
pub mod sharedsecret;
pub mod token;
pub mod user;
pub mod weaver;

#[cfg(target_os = "android")]
pub mod data;
#[cfg(target_os = "android")]
pub mod keymint;

#[cfg(target_os = "android")]
impl keystore::Decryptor for keymint::KeyMint<'_> {
    fn gcm_decrypt(&self, key_blob: &[u8], app_id: &[u8], nonce: &[u8], body: &[u8]) -> anyhow::Result<Vec<u8>> {
        // The keys unwrapped this way belong to the phone rather than to
        // any user, so none of them is guarded by a screen lock.
        keymint::KeyMint::gcm_decrypt(self, key_blob, app_id, nonce, body, None)
    }
}

use std::sync::OnceLock;

/// Where this side's words go once the recovery is up. The recovery's own
/// stderr does not reach the kernel log on a phone, and kmsg is the one place
/// that is readable afterwards, so the recovery hands a writer down here when
/// it starts. Until then the words go to stderr.
static LOGGER: OnceLock<Box<dyn Fn(&str) + Send + Sync>> = OnceLock::new();

/// Have this side's words go to `logger`.
pub fn set_logger(logger: impl Fn(&str) + Send + Sync + 'static) {
    let _ = LOGGER.set(Box::new(logger));
}

/// Say one line: through the writer the recovery set, or to stderr before it
/// has set one.
pub fn log(line: impl AsRef<str>) {
    let line = line.as_ref();
    match LOGGER.get() {
        Some(write) => write(line),
        None => eprintln!("{line}"),
    }
}

/// Whether a weaver-bound blob is preferred over one bound to plain bytes
/// where both are beside each other and the phone records neither.
///
/// The weaver is off by default: its HAL registers itself with the service
/// directory whether or not it can reach the secure element, so a weaver that
/// answers is no proof it can read a slot. The blob bound to plain bytes
/// opens with the same credential and needs nothing else, which is what a
/// recovery can actually do.
static WEAVER_FIRST: OnceLock<bool> = OnceLock::new();

/// Choose whether a weaver-bound blob is preferred; set once at start.
pub fn set_weaver_first(first: bool) {
    let _ = WEAVER_FIRST.set(first);
}

/// Whether a weaver-bound blob is preferred.
pub fn weaver_first() -> bool {
    *WEAVER_FIRST.get().unwrap_or(&false)
}

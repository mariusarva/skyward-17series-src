//! AES-256-GCM with a key this program holds, for what it keeps on the phone
//! sealed rather than in the clear. The key never comes from the secure
//! world here: that is [`KeyMint`](crate::keymint::KeyMint)'s to wrap, and
//! what this seals is sealed under a key that is itself wrapped there.

use aes_gcm::aead::{Aead, KeyInit, Payload};
use aes_gcm::{Aes256Gcm, Nonce};
use anyhow::{bail, Result};

/// The check bytes an AES-GCM ciphertext is closed with.
pub const TAG_BYTES: usize = 16;
/// How long the nonce is, which is never the same twice under one key.
pub const NONCE_BYTES: usize = 12;
/// The key's length, in bytes.
pub const KEY_BYTES: usize = 32;

/// `plain` sealed under `key` with `nonce`, `aad` bound in beside it. The
/// nonce is written before the ciphertext, which is followed by the check.
pub fn gcm_seal(key: &[u8], nonce: &[u8], plain: &[u8], aad: &[u8]) -> Result<Vec<u8>> {
    let cipher = cipher(key, nonce)?;
    cipher.encrypt(Nonce::from_slice(nonce), Payload { msg: plain, aad }).map_err(|_| anyhow::anyhow!("seal it"))
}

/// What [`gcm_seal`] wrote, opened. It fails where the key, the nonce, the
/// ciphertext or `aad` is not the one it was sealed with.
pub fn gcm_open(key: &[u8], nonce: &[u8], sealed: &[u8], aad: &[u8]) -> Result<Vec<u8>> {
    if sealed.len() < TAG_BYTES {
        bail!("{} bytes is too few to hold a check", sealed.len());
    }
    let cipher = cipher(key, nonce)?;
    cipher.decrypt(Nonce::from_slice(nonce), Payload { msg: sealed, aad }).map_err(|_| anyhow::anyhow!("what was sealed was not opened: another key, another nonce, or changed bytes"))
}

fn cipher(key: &[u8], nonce: &[u8]) -> Result<Aes256Gcm> {
    if key.len() != KEY_BYTES {
        bail!("a key is {KEY_BYTES} bytes, and this one is {}", key.len());
    }
    if nonce.len() != NONCE_BYTES {
        bail!("a nonce is {NONCE_BYTES} bytes, and this one is {}", nonce.len());
    }
    Ok(Aes256Gcm::new_from_slice(key).expect("the key is the length AES-256 takes"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_sealed_opens_with_the_same_key_and_nothing_else() {
        let key = [7u8; KEY_BYTES];
        let nonce = [1u8; NONCE_BYTES];
        let sealed = gcm_seal(&key, &nonce, b"123456", b"kept").unwrap();
        assert_eq!(sealed.len(), 6 + TAG_BYTES);
        assert_eq!(gcm_open(&key, &nonce, &sealed, b"kept").unwrap(), b"123456");
        assert!(gcm_open(&key, &nonce, &sealed, b"").is_err(), "what it is bound to is part of it");
        assert!(gcm_open(&[8u8; KEY_BYTES], &nonce, &sealed, b"kept").is_err(), "another key does not open it");
        let mut wrong = sealed.clone();
        wrong[0] ^= 1;
        assert!(gcm_open(&key, &nonce, &wrong, b"kept").is_err(), "nor does a changed ciphertext");
    }

    #[test]
    fn a_key_or_a_nonce_of_the_wrong_length_is_turned_down() {
        assert!(gcm_seal(&[0u8; 16], &[0u8; NONCE_BYTES], b"x", b"").is_err());
        assert!(gcm_seal(&[0u8; KEY_BYTES], &[0u8; 8], b"x", b"").is_err());
    }
}

//! Keys and tokens in settings.json, sealed to this Windows account.
//!
//! On Windows each one is written as `dpapi:<base64>`, sealed with DPAPI to the
//! signed-in user: a copy of the file (a backup tool, a synced folder, another
//! PC) carries no usable token. It doesn't stop a program running as the same
//! user, which can ask Windows to open it as Cerberus does.
//!
//! A value written before this (plain text) is still read, and sealed the next
//! time the settings are saved. One that can't be opened (the file came from
//! another user or PC) reads as missing: that account is signed out, and the
//! rest of the settings load as usual.

use serde::{Deserialize, Deserializer, Serializer};

const PREFIX: &str = "dpapi:";

/// For `#[serde(with = "crate::secret")]` on an `Option<String>`.
pub fn serialize<S: Serializer>(value: &Option<String>, out: S) -> Result<S::Ok, S::Error> {
    match value {
        Some(plain) => out.serialize_str(&seal(plain)),
        None => out.serialize_none(),
    }
}

pub fn deserialize<'de, D: Deserializer<'de>>(input: D) -> Result<Option<String>, D::Error> {
    Ok(Option::<String>::deserialize(input)?.and_then(|stored| open(&stored)))
}

fn seal(plain: &str) -> String {
    match protect(plain.as_bytes()) {
        Some(sealed) => {
            use base64::Engine;
            format!("{PREFIX}{}", base64::engine::general_purpose::STANDARD.encode(sealed))
        }
        // Windows refused (never seen in practice): kept as before rather than lost.
        None => plain.to_string(),
    }
}

fn open(stored: &str) -> Option<String> {
    let Some(encoded) = stored.strip_prefix(PREFIX) else {
        return Some(stored.to_string());
    };
    use base64::Engine;
    let sealed = base64::engine::general_purpose::STANDARD.decode(encoded).ok()?;
    String::from_utf8(unprotect(&sealed)?).ok()
}

/// Only Cerberus asks with this: another program of the same user calling DPAPI
/// on the bare blob gets nothing.
#[cfg(windows)]
const ENTROPY: &[u8] = b"Cerberus Launcher settings";

#[cfg(windows)]
fn protect(data: &[u8]) -> Option<Vec<u8>> {
    use windows_sys::Win32::Security::Cryptography::{CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptProtectData};
    let input = blob(data);
    let entropy = blob(ENTROPY);
    let mut output = CRYPT_INTEGER_BLOB { cbData: 0, pbData: std::ptr::null_mut() };
    // SAFETY: the input blobs point at live slices; Windows allocates the output, freed by `take`.
    let ok = unsafe { CryptProtectData(&input, std::ptr::null(), &entropy, std::ptr::null(), std::ptr::null(), CRYPTPROTECT_UI_FORBIDDEN, &mut output) };
    (ok != 0).then(|| take(output))
}

#[cfg(windows)]
fn unprotect(data: &[u8]) -> Option<Vec<u8>> {
    use windows_sys::Win32::Security::Cryptography::{CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptUnprotectData};
    let input = blob(data);
    let entropy = blob(ENTROPY);
    let mut output = CRYPT_INTEGER_BLOB { cbData: 0, pbData: std::ptr::null_mut() };
    // SAFETY: as in `protect`.
    let ok = unsafe { CryptUnprotectData(&input, std::ptr::null_mut(), &entropy, std::ptr::null(), std::ptr::null(), CRYPTPROTECT_UI_FORBIDDEN, &mut output) };
    (ok != 0).then(|| take(output))
}

#[cfg(windows)]
fn blob(data: &[u8]) -> windows_sys::Win32::Security::Cryptography::CRYPT_INTEGER_BLOB {
    windows_sys::Win32::Security::Cryptography::CRYPT_INTEGER_BLOB { cbData: data.len() as u32, pbData: data.as_ptr().cast_mut() }
}

/// Copies what Windows returned and frees it.
#[cfg(windows)]
fn take(output: windows_sys::Win32::Security::Cryptography::CRYPT_INTEGER_BLOB) -> Vec<u8> {
    if output.pbData.is_null() {
        return Vec::new();
    }
    // SAFETY: Windows filled `cbData` bytes at `pbData`, allocated with LocalAlloc.
    let bytes = unsafe { std::slice::from_raw_parts(output.pbData, output.cbData as usize) }.to_vec();
    unsafe { windows_sys::Win32::Foundation::LocalFree(output.pbData.cast()) };
    bytes
}

// Elsewhere (tests on Linux, a future port) nothing seals: plain as before.
#[cfg(not(windows))]
fn protect(_: &[u8]) -> Option<Vec<u8>> {
    None
}

#[cfg(not(windows))]
fn unprotect(_: &[u8]) -> Option<Vec<u8>> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(serde::Serialize, serde::Deserialize, PartialEq, Debug)]
    struct Holder {
        #[serde(default, with = "super", skip_serializing_if = "Option::is_none")]
        token: Option<String>,
    }

    #[test]
    fn a_token_goes_out_sealed_and_comes_back() {
        let json = serde_json::to_string(&Holder { token: Some("refresh-123".into()) }).unwrap();
        if cfg!(windows) {
            assert!(json.contains(PREFIX) && !json.contains("refresh-123"), "{json}");
        }
        assert_eq!(serde_json::from_str::<Holder>(&json).unwrap().token.as_deref(), Some("refresh-123"));
    }

    #[test]
    fn a_plain_token_from_before_still_reads() {
        let old: Holder = serde_json::from_str(r#"{"token":"plain-abc"}"#).unwrap();
        assert_eq!(old.token.as_deref(), Some("plain-abc"));
        assert_eq!(serde_json::from_str::<Holder>("{}").unwrap().token, None);
    }

    #[test]
    fn a_token_sealed_elsewhere_reads_as_signed_out_not_as_a_broken_file() {
        let foreign: Holder = serde_json::from_str(r#"{"token":"dpapi:AAAAAAAA"}"#).unwrap();
        assert_eq!(foreign.token, None);
        let garbage: Holder = serde_json::from_str(r#"{"token":"dpapi:!!not base64"}"#).unwrap();
        assert_eq!(garbage.token, None);
    }
}

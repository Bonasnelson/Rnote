//! The user's Claude API key, in Windows Credential Manager: encrypted for the
//! Windows account, and in no file of the app's.

/// A test run keeps its own entry, so that it never reaches the real key.
pub fn target() -> &'static str {
    if cfg!(debug_assertions) && std::env::var_os("RNOTES_DATA_DIR").is_some() {
        "RNotes test run: Claude API key"
    } else {
        "RNotes: Claude API key"
    }
}

#[cfg(windows)]
mod vault {
    use std::{io, ptr, slice};
    use windows_sys::Win32::Security::Credentials::{
        CRED_PERSIST_LOCAL_MACHINE, CRED_TYPE_GENERIC, CREDENTIALW, CredDeleteW, CredFree,
        CredReadW, CredWriteW,
    };

    const NOT_FOUND: i32 = 1168;

    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain([0]).collect()
    }

    pub fn write(target: &str, secret: &str) -> Result<(), String> {
        let mut name = wide(target);
        let mut blob = secret.as_bytes().to_vec();
        // SAFETY: every field not set below may be zero.
        let mut entry: CREDENTIALW = unsafe { std::mem::zeroed() };
        entry.Type = CRED_TYPE_GENERIC;
        entry.TargetName = name.as_mut_ptr();
        entry.CredentialBlobSize = blob.len() as u32;
        entry.CredentialBlob = blob.as_mut_ptr();
        entry.Persist = CRED_PERSIST_LOCAL_MACHINE;
        // SAFETY: `entry` points into `name` and `blob`, which outlive the call.
        if unsafe { CredWriteW(&entry, 0) } == 0 {
            return Err(io::Error::last_os_error().to_string());
        }
        Ok(())
    }

    pub fn read(target: &str) -> Option<String> {
        let name = wide(target);
        let mut entry: *mut CREDENTIALW = ptr::null_mut();
        // SAFETY: `name` ends in a zero; `entry` is freed below when it is set.
        if unsafe { CredReadW(name.as_ptr(), CRED_TYPE_GENERIC, 0, &mut entry) } == 0 {
            return None;
        }
        // SAFETY: the call succeeded, so `entry` and its blob are valid until freed.
        let secret = unsafe {
            let found = &*entry;
            let secret = (!found.CredentialBlob.is_null()).then(|| {
                slice::from_raw_parts(found.CredentialBlob, found.CredentialBlobSize as usize)
                    .to_vec()
            });
            CredFree(entry.cast());
            secret
        };
        String::from_utf8(secret?)
            .ok()
            .filter(|key| !key.is_empty())
    }

    /// Removing a key that is not there is not an error.
    pub fn delete(target: &str) -> Result<(), String> {
        let name = wide(target);
        // SAFETY: `name` ends in a zero.
        if unsafe { CredDeleteW(name.as_ptr(), CRED_TYPE_GENERIC, 0) } == 0 {
            let error = io::Error::last_os_error();
            if error.raw_os_error() != Some(NOT_FOUND) {
                return Err(error.to_string());
            }
        }
        Ok(())
    }
}

#[cfg(not(windows))]
mod vault {
    pub fn write(_: &str, _: &str) -> Result<(), String> {
        Err("A key can only be kept on Windows.".into())
    }
    pub fn read(_: &str) -> Option<String> {
        None
    }
    pub fn delete(_: &str) -> Result<(), String> {
        Ok(())
    }
}

pub use vault::{delete, read, write};

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    #[ignore = "writes to and removes from the real Credential Manager"]
    fn a_key_is_kept_read_back_and_removed() {
        let target = "RNotes unit test: not a key";
        write(target, "made-up-value").unwrap();
        assert_eq!(read(target).as_deref(), Some("made-up-value"));
        delete(target).unwrap();
        assert_eq!(read(target), None);
        delete(target).unwrap();
    }
}

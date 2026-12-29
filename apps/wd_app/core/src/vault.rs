//! Turns the sign-in token into what is written to disk, and back. Windows
//! encrypts it for the current user (DPAPI); elsewhere it is kept as is.
//! The stored form is the same as the Flutter client's, so a sign-in survives
//! the change of client.

#[cfg(windows)]
mod imp {
    use base64::{Engine as _, engine::general_purpose::STANDARD};
    use windows_sys::Win32::Foundation::LocalFree;
    use windows_sys::Win32::Security::Cryptography::{
        CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptProtectData, CryptUnprotectData,
    };

    const PREFIX: &str = "dpapi:";

    fn crypt(input: &[u8], protect: bool) -> Option<Vec<u8>> {
        let source = CRYPT_INTEGER_BLOB {
            cbData: u32::try_from(input.len()).ok()?,
            pbData: input.as_ptr().cast_mut(),
        };
        let mut target = CRYPT_INTEGER_BLOB {
            cbData: 0,
            pbData: std::ptr::null_mut(),
        };
        // SAFETY: `source` points at `input` for the whole call and is only
        // read. On success `target` owns a LocalAlloc buffer, freed below.
        unsafe {
            let ok = if protect {
                CryptProtectData(
                    &source,
                    std::ptr::null(),
                    std::ptr::null(),
                    std::ptr::null(),
                    std::ptr::null(),
                    CRYPTPROTECT_UI_FORBIDDEN,
                    &mut target,
                )
            } else {
                CryptUnprotectData(
                    &source,
                    std::ptr::null_mut(),
                    std::ptr::null(),
                    std::ptr::null(),
                    std::ptr::null(),
                    CRYPTPROTECT_UI_FORBIDDEN,
                    &mut target,
                )
            };
            if ok == 0 {
                return None;
            }
            let bytes = std::slice::from_raw_parts(target.pbData, target.cbData as usize).to_vec();
            LocalFree(target.pbData.cast());
            Some(bytes)
        }
    }

    /// `None` when the token cannot be encrypted; it is then not saved at all.
    pub fn seal(token: &str) -> Option<String> {
        Some(format!(
            "{PREFIX}{}",
            STANDARD.encode(crypt(token.as_bytes(), true)?)
        ))
    }

    /// `None` when another user or computer wrote `stored`. Plain values from
    /// earlier builds are returned unchanged.
    pub fn open(stored: &str) -> Option<String> {
        let Some(sealed) = stored.strip_prefix(PREFIX) else {
            return Some(stored.to_owned());
        };
        String::from_utf8(crypt(&STANDARD.decode(sealed).ok()?, false)?).ok()
    }
}

#[cfg(not(windows))]
mod imp {
    pub fn seal(token: &str) -> Option<String> {
        Some(token.to_owned())
    }

    pub fn open(stored: &str) -> Option<String> {
        Some(stored.to_owned())
    }
}

pub use imp::{open, seal};

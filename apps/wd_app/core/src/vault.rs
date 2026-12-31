//! Turns the sign-in token and remembered password into what is written to
//! disk, and back. Windows encrypts them for the current user (DPAPI);
//! elsewhere AES-256-GCM with a key file that only the owner can read.
//! On Windows the stored form is the same as the Flutter client's, so a sign-in survives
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
    pub fn seal(_dir: &std::path::Path, token: &str) -> Option<String> {
        Some(format!(
            "{PREFIX}{}",
            STANDARD.encode(crypt(token.as_bytes(), true)?)
        ))
    }

    /// `None` when another user or computer wrote `stored`. Plain values from
    /// earlier builds are returned unchanged.
    pub fn open(_dir: &std::path::Path, stored: &str) -> Option<String> {
        let Some(sealed) = stored.strip_prefix(PREFIX) else {
            return Some(stored.to_owned());
        };
        String::from_utf8(crypt(&STANDARD.decode(sealed).ok()?, false)?).ok()
    }

    /// False for a plain value written by an earlier build.
    pub fn is_sealed(stored: &str) -> bool {
        stored.starts_with(PREFIX)
    }
}

#[cfg(not(windows))]
mod imp {
    use std::{
        io::{Read as _, Write as _},
        os::unix::fs::OpenOptionsExt as _,
        path::Path,
    };

    use base64::{Engine as _, engine::general_purpose::STANDARD};
    use ring::{
        aead::{AES_256_GCM, Aad, LessSafeKey, NONCE_LEN, Nonce, UnboundKey},
        rand::{SecureRandom as _, SystemRandom},
    };

    const PREFIX: &str = "enc1:";
    const KEY_FILE: &str = "vault.key";

    /// The random key of this installation, readable by the owner only. It is
    /// made on the first use.
    fn key(dir: &Path) -> Option<LessSafeKey> {
        let path = dir.join(KEY_FILE);
        let mut bytes = [0u8; 32];
        match std::fs::File::open(&path) {
            Ok(mut file) => file.read_exact(&mut bytes).ok()?,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                SystemRandom::new().fill(&mut bytes).ok()?;
                std::fs::create_dir_all(dir).ok()?;
                let mut file = std::fs::OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .mode(0o600)
                    .open(&path)
                    .ok()?;
                file.write_all(&bytes).ok()?;
                file.sync_all().ok()?;
            }
            Err(_) => return None,
        }
        Some(LessSafeKey::new(UnboundKey::new(&AES_256_GCM, &bytes).ok()?))
    }

    /// `None` when the value cannot be encrypted; it is then not saved at all.
    pub fn seal(dir: &Path, plain: &str) -> Option<String> {
        let mut nonce = [0u8; NONCE_LEN];
        SystemRandom::new().fill(&mut nonce).ok()?;
        let mut data = plain.as_bytes().to_vec();
        key(dir)?
            .seal_in_place_append_tag(
                Nonce::assume_unique_for_key(nonce),
                Aad::empty(),
                &mut data,
            )
            .ok()?;
        let mut sealed = nonce.to_vec();
        sealed.append(&mut data);
        Some(format!("{PREFIX}{}", STANDARD.encode(sealed)))
    }

    /// `None` when the key of another installation wrote `stored`. Plain values
    /// from earlier builds are returned unchanged.
    pub fn open(dir: &Path, stored: &str) -> Option<String> {
        let Some(sealed) = stored.strip_prefix(PREFIX) else {
            return Some(stored.to_owned());
        };
        let mut sealed = STANDARD.decode(sealed).ok()?;
        if sealed.len() < NONCE_LEN {
            return None;
        }
        let mut data = sealed.split_off(NONCE_LEN);
        let nonce = Nonce::try_assume_unique_for_key(&sealed).ok()?;
        let plain = key(dir)?
            .open_in_place(nonce, Aad::empty(), &mut data)
            .ok()?;
        String::from_utf8(plain.to_vec()).ok()
    }

    /// False for a plain value written by an earlier build.
    pub fn is_sealed(stored: &str) -> bool {
        stored.starts_with(PREFIX)
    }
}

pub use imp::{is_sealed, open, seal};

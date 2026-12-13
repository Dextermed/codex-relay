use base64::{engine::general_purpose::STANDARD, Engine as _};

#[cfg(windows)]
mod imp {
    use super::*;
    use windows_sys::Win32::Foundation::LocalFree;
    use windows_sys::Win32::Security::Cryptography::{
        CryptProtectData, CryptUnprotectData, CRYPT_INTEGER_BLOB,
    };

    const ENTROPY: &[u8] = b"CodexRelay.v1";

    fn blob(data: *mut u8, len: usize) -> CRYPT_INTEGER_BLOB {
        CRYPT_INTEGER_BLOB {
            cbData: len as u32,
            pbData: data,
        }
    }

    pub fn protect(plain: &[u8]) -> Result<String, String> {
        if plain.is_empty() {
            return Ok(String::new());
        }
        unsafe {
            let mut input = blob(plain.as_ptr() as *mut u8, plain.len());
            let mut entropy = blob(ENTROPY.as_ptr() as *mut u8, ENTROPY.len());
            let mut out = blob(std::ptr::null_mut(), 0);
            let ok = CryptProtectData(
                &mut input,
                std::ptr::null(),
                &mut entropy,
                std::ptr::null(),
                std::ptr::null(),
                0,
                &mut out,
            );
            if ok == 0 {
                return Err(format!(
                    "Windows could not encrypt the token: {}",
                    std::io::Error::last_os_error()
                ));
            }
            let bytes = std::slice::from_raw_parts(out.pbData, out.cbData as usize);
            let encoded = STANDARD.encode(bytes);
            LocalFree(out.pbData as *mut core::ffi::c_void);
            Ok(encoded)
        }
    }

    pub fn unprotect(encoded: &str) -> Result<Vec<u8>, String> {
        if encoded.is_empty() {
            return Ok(Vec::new());
        }
        let mut raw = STANDARD
            .decode(encoded)
            .map_err(|_| "Stored token is not valid base64".to_string())?;
        unsafe {
            let mut input = blob(raw.as_mut_ptr(), raw.len());
            let mut entropy = blob(ENTROPY.as_ptr() as *mut u8, ENTROPY.len());
            let mut out = blob(std::ptr::null_mut(), 0);
            let ok = CryptUnprotectData(
                &mut input,
                std::ptr::null_mut(),
                &mut entropy,
                std::ptr::null(),
                std::ptr::null(),
                0,
                &mut out,
            );
            if ok == 0 {
                return Err(format!(
                    "Windows could not decrypt the stored token: {}",
                    std::io::Error::last_os_error()
                ));
            }
            let bytes = std::slice::from_raw_parts(out.pbData, out.cbData as usize).to_vec();
            LocalFree(out.pbData as *mut core::ffi::c_void);
            Ok(bytes)
        }
    }
}

#[cfg(not(windows))]
mod imp {
    use super::*;
    pub fn protect(plain: &[u8]) -> Result<String, String> {
        Ok(STANDARD.encode(plain))
    }
    pub fn unprotect(encoded: &str) -> Result<Vec<u8>, String> {
        STANDARD
            .decode(encoded)
            .map_err(|_| "Stored token is not valid base64".to_string())
    }
}

pub use imp::{protect, unprotect};

pub fn encrypt_text(plain: &str) -> Result<String, String> {
    protect(plain.as_bytes())
}

pub fn decrypt_text(encoded: &str) -> Result<String, String> {
    let bytes = unprotect(encoded)?;
    String::from_utf8(bytes).map_err(|_| "Stored token is not valid UTF-8".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(windows)]
    #[test]
    fn round_trips_through_dpapi() {
        let secret = "{\"tokens\":{\"access_token\":\"abc\"}}";
        let enc = encrypt_text(secret).unwrap();
        assert_ne!(enc, secret);
        assert_eq!(decrypt_text(&enc).unwrap(), secret);
    }
}

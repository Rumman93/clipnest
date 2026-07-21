use argon2::Argon2;
use base64::{engine::general_purpose::STANDARD, Engine};
use chacha20poly1305::{
    aead::{Aead, KeyInit},
    XChaCha20Poly1305, XNonce,
};
use rand_core::{OsRng, RngCore};

use crate::error::{ClipNestError, Result};

pub fn random_bytes<const N: usize>() -> Result<[u8; N]> {
    let mut bytes = [0u8; N];
    OsRng.fill_bytes(&mut bytes);
    Ok(bytes)
}

pub fn derive_key(passphrase: &str, salt: &[u8]) -> Result<[u8; 32]> {
    if passphrase.len() < 8 {
        return Err(ClipNestError::InvalidInput(
            "vault passphrase must be at least 8 characters".into(),
        ));
    }
    let mut key = [0u8; 32];
    Argon2::default()
        .hash_password_into(passphrase.as_bytes(), salt, &mut key)
        .map_err(|error| ClipNestError::Crypto(error.to_string()))?;
    Ok(key)
}

pub fn encrypt_text(plaintext: &str, key: &[u8; 32]) -> Result<String> {
    let cipher = XChaCha20Poly1305::new(key.into());
    let nonce_bytes = random_bytes::<24>()?;
    let nonce = XNonce::from_slice(&nonce_bytes);
    let ciphertext = cipher
        .encrypt(nonce, plaintext.as_bytes())
        .map_err(|error| ClipNestError::Crypto(error.to_string()))?;
    let mut packed = nonce_bytes.to_vec();
    packed.extend(ciphertext);
    Ok(STANDARD.encode(packed))
}

pub fn decrypt_text(encoded: &str, key: &[u8; 32]) -> Result<String> {
    let packed = STANDARD
        .decode(encoded)
        .map_err(|error| ClipNestError::Crypto(error.to_string()))?;
    if packed.len() < 25 {
        return Err(ClipNestError::Crypto("invalid encrypted payload".into()));
    }
    let (nonce_bytes, ciphertext) = packed.split_at(24);
    let cipher = XChaCha20Poly1305::new(key.into());
    let plaintext = cipher
        .decrypt(XNonce::from_slice(nonce_bytes), ciphertext)
        .map_err(|_| ClipNestError::Crypto("wrong passphrase or corrupted payload".into()))?;
    String::from_utf8(plaintext).map_err(|error| ClipNestError::Crypto(error.to_string()))
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encrypts_and_decrypts() {
        let key = derive_key("correct horse battery staple", b"0123456789abcdef").unwrap();
        let encrypted = encrypt_text("secret", &key).unwrap();
        assert_ne!(encrypted, "secret");
        assert_eq!(decrypt_text(&encrypted, &key).unwrap(), "secret");
    }
}

pub mod auth;
pub mod jwt;
pub mod session;
pub mod refresh;

use crate::server::error::AppError;
use argon2::{
    Algorithm, Argon2, Params, Version,
    password_hash::{PasswordHasher, PasswordVerifier, phc::PasswordHash},
};

type Hash = String;

/// # Generate Salt
/// Handle Unique Salt Generation.
fn generate_salt(password: &str) -> &[u8] {
    password[password.len() / 2..].as_bytes()
}

/// # Hash Password
/// Handle Password Hash Generation.
pub fn hash_password(password: &str) -> Result<Hash, AppError> {
    let salt = generate_salt(password); // Generate Password Unique Salt.

    let argon2 = Argon2::new_with_secret(
        salt,
        Algorithm::default(),
        Version::default(),
        Params::default(),
    )?;

    Ok(argon2
        .hash_password(/* Generate Hash */ password.as_bytes())?
        .to_string())
}

/// # Verify Password
/// Handle Password - Hash Verification.
fn verify_password(password: &str, password_hash: Hash) -> Result<(), AppError> {
    let parsed_hash = PasswordHash::new(&password_hash)?;
    let salt = generate_salt(password); // Generate Password Unique Salt.

    let argon2 = Argon2::new_with_secret(
        salt,
        Algorithm::default(),
        Version::default(),
        Params::default(),
    )?;
    // Verify.
    let _ = argon2.verify_password(password.as_bytes(), &parsed_hash)?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn password_hashing_test() {
        let hash = hash_password("Nexaeus123");
        assert!(hash.is_ok());
    }

    #[test]
    fn password_verification_test() {
        let password = "Nexaeus123";
        let hash = hash_password(password).unwrap();

        assert!(verify_password(password, hash).is_ok());
    }
}

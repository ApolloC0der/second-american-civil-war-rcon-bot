//! The compiled-in owner identity and [`Secret`].
//!
//! The owner ID is pinned by a SHA-256 fingerprint, checked at startup.

mod secret;

pub use secret::Secret;

use std::collections::HashSet;

use sha2::{Digest, Sha256};

/// Why the bot refuses to start.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnerGuardError(pub String);

impl std::fmt::Display for OwnerGuardError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for OwnerGuardError {}

/// Namespace for the guard, mirroring the C# static class.
#[derive(Debug)]
pub struct OwnerGuard;

impl OwnerGuard {
    pub const SUPER_OWNER_ID: u64 = 678_362_059_905_171_471;
    /// SHA-256 of the decimal Discord user ID.
    pub const FINGERPRINT: &'static str =
        "9d0596cc7e11577871ae279dcf2c66a11773cdb9a5cc54802ce69bbf0785fb2e";

    #[must_use]
    pub fn is_master_owner(user_id: u64) -> bool {
        user_id == Self::SUPER_OWNER_ID
    }

    /// The fingerprint of the built-in identity as compiled.
    #[must_use]
    pub fn compute() -> String {
        let digest = Sha256::digest(Self::SUPER_OWNER_ID.to_string().as_bytes());
        digest.iter().map(|b| format!("{b:02x}")).collect()
    }

    /// Refuse to start when the built-in identity has been removed or edited.
    ///
    /// # Errors
    /// When the ID is missing or the fingerprint does not match.
    pub fn verify() -> Result<(), OwnerGuardError> {
        if Self::SUPER_OWNER_ID == 0 {
            return Err(OwnerGuardError(
                "a built-in master owner id has been removed".to_owned(),
            ));
        }
        let actual = Self::compute();
        if !constant_time_eq(actual.as_bytes(), Self::FINGERPRINT.as_bytes()) {
            return Err(OwnerGuardError(format!(
                "the built-in owner identity does not match its fingerprint - it has been edited. Expected {}, computed {actual}. The bot will not start.",
                Self::FINGERPRINT
            )));
        }
        Ok(())
    }

    /// The resolved super-owner set must still hold the built-in super owner.
    ///
    /// # Errors
    /// When the identity fails [`Self::verify`] or the super owner was filtered out.
    pub fn verify_owners(super_owners: &HashSet<u64>) -> Result<(), OwnerGuardError> {
        Self::verify()?;
        if !super_owners.contains(&Self::SUPER_OWNER_ID) {
            return Err(OwnerGuardError(format!(
                "the built-in super owner {} is missing from the resolved owner set. Something is filtering it out after it is added. The bot will not start.",
                Self::SUPER_OWNER_ID
            )));
        }
        Ok(())
    }

    /// The configured super owners plus the built-in one, verified.
    ///
    /// # Errors
    /// As [`Self::verify_owners`].
    pub fn with_built_in_owners(
        configured: impl IntoIterator<Item = u64>,
    ) -> Result<HashSet<u64>, OwnerGuardError> {
        let mut set: HashSet<u64> = configured.into_iter().collect();
        set.insert(Self::SUPER_OWNER_ID);
        Self::verify_owners(&set)?;
        Ok(set)
    }
}

/// Compare without an early exit, as `CryptographicOperations.FixedTimeEquals` does.
fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0_u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

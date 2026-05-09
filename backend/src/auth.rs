use argon2::{
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use chrono::{DateTime, Duration, Utc};
use password_hash::rand_core::OsRng;
use serde::{Deserialize, Serialize};

use crosspath_shared::Role;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserAccount {
    pub username: String,
    pub password_hash: String,
    pub role: Role,
    pub failed_attempts: u32,
    pub locked_until: Option<DateTime<Utc>>,
}

impl UserAccount {
    pub fn new(username: &str, password: &str, role: Role) -> Self {
        let salt = SaltString::generate(&mut OsRng);
        let hash = Argon2::default()
            .hash_password(password.as_bytes(), &salt)
            .expect("hash password")
            .to_string();
        Self {
            username: username.to_string(),
            password_hash: hash,
            role,
            failed_attempts: 0,
            locked_until: None,
        }
    }
}

pub fn verify_password(user: &UserAccount, password: &str) -> bool {
    PasswordHash::new(&user.password_hash)
        .ok()
        .and_then(|parsed| {
            Argon2::default()
                .verify_password(password.as_bytes(), &parsed)
                .ok()
        })
        .is_some()
}

pub fn should_lock_out(user: &UserAccount) -> bool {
    user.locked_until
        .map(|locked_until| locked_until > Utc::now())
        .unwrap_or(false)
}

pub fn register_failure(user: &mut UserAccount) {
    user.failed_attempts += 1;
    if user.failed_attempts >= 5 {
        user.locked_until = Some(Utc::now() + Duration::minutes(15));
        user.failed_attempts = 0;
    }
}

pub fn clear_lockout(user: &mut UserAccount) {
    user.failed_attempts = 0;
    user.locked_until = None;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn password_round_trip_works() {
        let user = UserAccount::new("analyst", "secret", Role::Analyst);
        assert!(verify_password(&user, "secret"));
        assert!(!verify_password(&user, "nope"));
    }

    #[test]
    fn failure_threshold_locks_account() {
        let mut user = UserAccount::new("viewer", "secret", Role::Viewer);
        for _ in 0..5 {
            register_failure(&mut user);
        }
        assert!(should_lock_out(&user));
    }
}

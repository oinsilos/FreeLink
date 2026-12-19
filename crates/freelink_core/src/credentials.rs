use std::collections::HashMap;
use std::sync::Mutex;

use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum CredentialError {
    #[error("credential not found")]
    NotFound,
    #[error("invalid credential input")]
    InvalidInput,
    #[error("platform credential storage unavailable")]
    Unavailable,
}

pub trait CredentialStore {
    fn put(&self, key: &str, value: &[u8]) -> Result<(), CredentialError>;
    fn get(&self, key: &str) -> Result<Vec<u8>, CredentialError>;
    fn delete(&self, key: &str) -> Result<bool, CredentialError>;
}

#[cfg(target_os = "windows")]
pub struct WindowsCredentialStore;

#[cfg(target_os = "windows")]
fn platform_error(error: keyring::Error) -> CredentialError {
    match error {
        keyring::Error::NoEntry => CredentialError::NotFound,
        keyring::Error::Invalid(..) | keyring::Error::TooLong(..) => CredentialError::InvalidInput,
        _ => CredentialError::Unavailable,
    }
}

#[cfg(target_os = "windows")]
impl WindowsCredentialStore {
    fn entry(&self, key: &str) -> Result<keyring::Entry, CredentialError> {
        if key.is_empty() || key.contains('\0') {
            return Err(CredentialError::InvalidInput);
        }
        let credential = keyring::windows::WinCredential::new_with_target(
            Some(&format!("FreeLink/credentials/{key}")),
            "FreeLink",
            "local-user",
        )
        .map_err(platform_error)?;
        Ok(keyring::Entry::new_with_credential(Box::new(credential)))
    }
}

#[cfg(target_os = "windows")]
impl CredentialStore for WindowsCredentialStore {
    fn put(&self, key: &str, value: &[u8]) -> Result<(), CredentialError> {
        self.entry(key)?.set_secret(value).map_err(platform_error)
    }

    fn get(&self, key: &str) -> Result<Vec<u8>, CredentialError> {
        self.entry(key)?.get_secret().map_err(platform_error)
    }

    fn delete(&self, key: &str) -> Result<bool, CredentialError> {
        match self.entry(key)?.delete_credential() {
            Ok(()) => Ok(true),
            Err(keyring::Error::NoEntry) => Ok(false),
            Err(error) => Err(platform_error(error)),
        }
    }
}

#[cfg(target_os = "linux")]
fn linux_platform_error(error: keyring::Error) -> CredentialError {
    match error {
        keyring::Error::NoEntry => CredentialError::NotFound,
        keyring::Error::Invalid(..) | keyring::Error::TooLong(..) => CredentialError::InvalidInput,
        _ => CredentialError::Unavailable,
    }
}

#[cfg(target_os = "linux")]
pub struct LinuxCredentialStore;

#[cfg(target_os = "linux")]
impl LinuxCredentialStore {
    fn entry(&self, key: &str) -> Result<keyring::Entry, CredentialError> {
        if key.is_empty() || key.contains('\0') {
            return Err(CredentialError::InvalidInput);
        }
        let credential = keyring::secret_service::SsCredential::new_with_target(
            None,
            "FreeLink/credentials",
            &format!("FreeLink/{key}"),
        )
        .map_err(linux_platform_error)?;
        Ok(keyring::Entry::new_with_credential(Box::new(credential)))
    }
}

#[cfg(target_os = "linux")]
impl CredentialStore for LinuxCredentialStore {
    fn put(&self, key: &str, value: &[u8]) -> Result<(), CredentialError> {
        self.entry(key)?
            .set_secret(value)
            .map_err(linux_platform_error)
    }

    fn get(&self, key: &str) -> Result<Vec<u8>, CredentialError> {
        self.entry(key)?.get_secret().map_err(linux_platform_error)
    }

    fn delete(&self, key: &str) -> Result<bool, CredentialError> {
        match self.entry(key)?.delete_credential() {
            Ok(()) => Ok(true),
            Err(keyring::Error::NoEntry) => Ok(false),
            Err(error) => Err(linux_platform_error(error)),
        }
    }
}

#[derive(Default)]
pub struct MemoryCredentialStore {
    values: Mutex<HashMap<String, Vec<u8>>>,
}

impl CredentialStore for MemoryCredentialStore {
    fn put(&self, key: &str, value: &[u8]) -> Result<(), CredentialError> {
        self.values
            .lock()
            .unwrap()
            .insert(key.to_owned(), value.to_vec());
        Ok(())
    }

    fn get(&self, key: &str) -> Result<Vec<u8>, CredentialError> {
        self.values
            .lock()
            .unwrap()
            .get(key)
            .cloned()
            .ok_or(CredentialError::NotFound)
    }

    fn delete(&self, key: &str) -> Result<bool, CredentialError> {
        Ok(self.values.lock().unwrap().remove(key).is_some())
    }
}

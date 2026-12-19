use std::collections::HashMap;
use std::sync::Mutex;

use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum CredentialError {
    #[error("credential not found")]
    NotFound,
}

pub trait CredentialStore {
    fn put(&self, key: &str, value: &[u8]) -> Result<(), CredentialError>;
    fn get(&self, key: &str) -> Result<Vec<u8>, CredentialError>;
    fn delete(&self, key: &str) -> Result<bool, CredentialError>;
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

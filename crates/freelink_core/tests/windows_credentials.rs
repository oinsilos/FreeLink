#![cfg(target_os = "windows")]

use freelink_core::credentials::{CredentialError, CredentialStore, WindowsCredentialStore};
use std::time::{SystemTime, UNIX_EPOCH};

struct TestCredential(String);

impl Drop for TestCredential {
    fn drop(&mut self) {
        let _ = WindowsCredentialStore.delete(&self.0);
    }
}

#[test]
fn windows_credentials_persist_across_instances_and_delete() {
    let key = TestCredential(format!(
        "contract-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let store = WindowsCredentialStore;
    assert_eq!(store.get(&key.0), Err(CredentialError::NotFound));
    assert!(!store.delete(&key.0).unwrap());
    store.put(&key.0, &[0, 255, 17]).unwrap();
    assert_eq!(WindowsCredentialStore.get(&key.0).unwrap(), [0, 255, 17]);
    store.put(&key.0, b"replacement-test-value").unwrap();
    assert_eq!(
        WindowsCredentialStore.get(&key.0).unwrap(),
        b"replacement-test-value"
    );
    assert!(WindowsCredentialStore.delete(&key.0).unwrap());
    assert_eq!(store.get(&key.0), Err(CredentialError::NotFound));
    assert!(!store.delete(&key.0).unwrap());
}

#[test]
fn windows_rejects_invalid_input_without_echoing_secrets() {
    let store = WindowsCredentialStore;
    assert_eq!(
        store.put("", b"test-secret"),
        Err(CredentialError::InvalidInput)
    );
    assert_eq!(store.get("bad\0key"), Err(CredentialError::InvalidInput));
    assert_eq!(store.delete(""), Err(CredentialError::InvalidInput));
    assert_eq!(
        store.put("x", &[7; 2561]),
        Err(CredentialError::InvalidInput)
    );
    assert_eq!(
        store.get(&"x".repeat(33000)),
        Err(CredentialError::InvalidInput)
    );
}

#![cfg(target_os = "linux")]

use freelink_core::credentials::{CredentialError, CredentialStore, LinuxCredentialStore};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

#[test]
fn invalid_keys_are_rejected_before_contacting_the_service() {
    let store = LinuxCredentialStore;
    for key in ["", "invalid\0key"] {
        assert_eq!(
            store.put(key, b"test-only"),
            Err(CredentialError::InvalidInput)
        );
        assert_eq!(store.get(key), Err(CredentialError::InvalidInput));
        assert_eq!(store.delete(key), Err(CredentialError::InvalidInput));
    }
}

#[test]
fn unavailable_service_does_not_fall_back() {
    let output = Command::new(std::env::current_exe().unwrap())
        .args(["--ignored", "--exact", "unavailable_service_child"])
        .env(
            "DBUS_SESSION_BUS_ADDRESS",
            "unix:path=/nonexistent/freelink-test-bus",
        )
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
#[ignore = "subprocess helper with deliberately unavailable D-Bus"]
fn unavailable_service_child() {
    let store = LinuxCredentialStore;
    assert_eq!(
        store.put("unavailable-test", b"test-only"),
        Err(CredentialError::Unavailable)
    );
    assert_eq!(
        store.get("unavailable-test"),
        Err(CredentialError::Unavailable)
    );
    assert_eq!(
        store.delete("unavailable-test"),
        Err(CredentialError::Unavailable)
    );
}

struct TestCredential(String);

impl Drop for TestCredential {
    fn drop(&mut self) {
        let _ = LinuxCredentialStore.delete(&self.0);
    }
}

#[test]
#[ignore = "requires an isolated unlocked Secret Service session"]
fn secret_service_round_trip_persists_across_instances() {
    let key = TestCredential(format!(
        "integration-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let other = TestCredential(format!("{}-other", key.0));
    let store = LinuxCredentialStore;
    assert_eq!(store.get(&key.0), Err(CredentialError::NotFound));
    assert!(!store.delete(&key.0).unwrap());
    store.put(&key.0, &[0, 255, 17]).unwrap();
    store.put(&other.0, b"other-test-only").unwrap();
    assert_eq!(LinuxCredentialStore.get(&key.0).unwrap(), [0, 255, 17]);
    store.put(&key.0, b"replacement-test-only").unwrap();
    assert_eq!(
        LinuxCredentialStore.get(&key.0).unwrap(),
        b"replacement-test-only"
    );
    assert_eq!(store.get(&other.0).unwrap(), b"other-test-only");
    assert!(store.delete(&key.0).unwrap());
    assert_eq!(store.get(&key.0), Err(CredentialError::NotFound));
    assert!(!store.delete(&key.0).unwrap());
    assert!(store.delete(&other.0).unwrap());
}

#![cfg(target_os = "windows")]

use freelink_core::credentials::{CredentialError, CredentialStore, WindowsCredentialStore};
use std::process::Command;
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
#[ignore = "仅由父测试启动为独立进程"]
fn windows_credential_child() {
    let key = std::env::var("FREELINK_CREDENTIAL_TEST_KEY").unwrap();
    let operation = std::env::var("FREELINK_CREDENTIAL_TEST_OPERATION").unwrap();
    let store = WindowsCredentialStore;
    match operation.as_str() {
        "replace" => {
            assert_eq!(store.get(&key).unwrap(), [0, 255, 17]);
            store.put(&key, &[3, 0, 254]).unwrap();
        }
        "delete" => {
            assert_eq!(store.get(&key).unwrap(), [3, 0, 254]);
            assert!(store.delete(&key).unwrap());
        }
        _ => panic!("未知测试操作"),
    }
}

#[test]
fn windows_credentials_survive_process_boundaries() {
    let key = TestCredential(format!(
        "cross-process-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let store = WindowsCredentialStore;
    store.put(&key.0, &[0, 255, 17]).unwrap();
    for operation in ["replace", "delete"] {
        let output = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "windows_credential_child",
                "--ignored",
                "--nocapture",
            ])
            .env("FREELINK_CREDENTIAL_TEST_KEY", &key.0)
            .env("FREELINK_CREDENTIAL_TEST_OPERATION", operation)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "子进程失败: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(
            String::from_utf8_lossy(&output.stdout)
                .contains("test windows_credential_child ... ok"),
            "子进程必须实际执行凭据契约"
        );
        if operation == "replace" {
            assert_eq!(store.get(&key.0).unwrap(), [3, 0, 254]);
        }
    }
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

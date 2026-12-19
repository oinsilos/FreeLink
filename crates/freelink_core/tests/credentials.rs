use freelink_core::credentials::{CredentialError, CredentialStore, MemoryCredentialStore};
use freelink_core::model::{Device, SessionRecord};
use freelink_core::store::Store;

#[test]
fn credential_store_round_trip_does_not_touch_snapshot() {
    let credentials = MemoryCredentialStore::default();
    credentials.put("device-1", b"private-token").unwrap();
    assert_eq!(credentials.get("device-1").unwrap(), b"private-token");
    assert!(credentials.delete("device-1").unwrap());
    assert_eq!(credentials.get("device-1"), Err(CredentialError::NotFound));

    let mut store = Store::new();
    let device = store.add_device(Device::new("desktop-a".into(), "Windows".into()));
    store.open_session(SessionRecord::new(device.id));
    let snapshot = store.snapshot_json().unwrap().to_string();
    assert!(!snapshot.contains("private-token"));
}

#[test]
fn missing_and_repeated_delete_are_explicit() {
    let credentials = MemoryCredentialStore::default();
    assert_eq!(credentials.get("missing"), Err(CredentialError::NotFound));
    assert!(!credentials.delete("missing").unwrap());
    credentials.put("k", b"v").unwrap();
    assert!(credentials.delete("k").unwrap());
    assert!(!credentials.delete("k").unwrap());
}

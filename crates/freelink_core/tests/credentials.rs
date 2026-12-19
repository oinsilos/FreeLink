use freelink_core::credentials::{CredentialError, CredentialStore, MemoryCredentialStore};
use freelink_core::model::{Device, SessionRecord};
use freelink_core::store::Store;

#[test]
fn credential_store_round_trip_does_not_touch_snapshot() {
    let credentials = MemoryCredentialStore::default();
    credentials.put("device-1", b"private-token").unwrap();
    assert_eq!(credentials.get("device-1").unwrap(), b"private-token");

    let mut store = Store::new();
    let device = store.add_device(Device::new("desktop-a".into(), "Windows".into()));
    store.open_session(SessionRecord::new(device.id)).unwrap();
    let snapshot = store.snapshot_json().unwrap().to_string();
    assert!(!snapshot.contains("private-token"));
    assert_eq!(credentials.get("device-1").unwrap(), b"private-token");
    assert!(credentials.delete("device-1").unwrap());
    assert_eq!(credentials.get("device-1"), Err(CredentialError::NotFound));
}

#[test]
fn stores_owned_bytes_and_isolates_keys_and_instances() {
    let credentials = MemoryCredentialStore::default();
    let mut value = vec![0, 255, 17];
    credentials.put("a", &value).unwrap();
    value[0] = 42;
    credentials.put("b", b"other").unwrap();
    let mut retrieved = credentials.get("a").unwrap();
    assert_eq!(retrieved, [0, 255, 17]);
    retrieved[0] = 99;
    assert_eq!(credentials.get("a").unwrap(), [0, 255, 17]);
    credentials.put("a", b"replacement").unwrap();
    assert_eq!(credentials.get("a").unwrap(), b"replacement");
    assert_eq!(credentials.get("b").unwrap(), b"other");
    assert_eq!(
        MemoryCredentialStore::default().get("a"),
        Err(CredentialError::NotFound)
    );
    assert!(credentials.delete("a").unwrap());
    assert_eq!(credentials.get("b").unwrap(), b"other");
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

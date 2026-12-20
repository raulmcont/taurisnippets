use keyring::Entry;
use serde::{Serialize, de::DeserializeOwned};

const DEFAULT_SERVICE: &str = "com.tuapp.secure-storage";

pub struct SecureStorage {
    service: String,
}

impl SecureStorage {
    pub fn new(service: impl Into<String>) -> Self {
        Self {
            service: service.into(),
        }
    }

    fn entry(&self, key: &str) -> Result<Entry, String> {
        Entry::new(&self.service, key).map_err(|e| e.to_string())
    }

    pub fn set(&self, key: &str, value: &str) -> Result<(), String> {
        self.entry(key)?
            .set_password(value)
            .map_err(|e| e.to_string())
    }

    pub fn get(&self, key: &str) -> Result<Option<String>, String> {
        match self.entry(key)?.get_password() {
            Ok(value) => Ok(Some(value)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(e) => Err(e.to_string()),
        }
    }

    pub fn exists(&self, key: &str) -> Result<bool, String> {
        Ok(self.get(key)?.is_some())
    }

    pub fn delete(&self, key: &str) -> Result<(), String> {
        match self.entry(key)?.delete_password() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(e) => Err(e.to_string()),
        }
    }

    /// Reemplaza el valor devolviendo el anterior (útil para rotar refresh_tokens).
    pub fn replace(&self, key: &str, new_value: &str) -> Result<Option<String>, String> {
        let previous = self.get(key)?;
        self.set(key, new_value)?;
        Ok(previous)
    }

    pub fn set_json<T: Serialize>(&self, key: &str, value: &T) -> Result<(), String> {
        let serialized = serde_json::to_string(value).map_err(|e| e.to_string())?;
        self.set(key, &serialized)
    }

    pub fn get_json<T: DeserializeOwned>(&self, key: &str) -> Result<Option<T>, String> {
        let Some(raw) = self.get(key)? else {
            return Ok(None);
        };
        let parsed = serde_json::from_str(&raw).map_err(|e| e.to_string())?;
        Ok(Some(parsed))
    }

    pub fn set_many(&self, entries: &[(String, String)]) -> Result<(), String> {
        for (key, value) in entries {
            self.set(key, value)?;
        }
        Ok(())
    }

    pub fn delete_many(&self, keys: &[String]) -> Result<(), String> {
        for key in keys {
            self.delete(key)?;
        }
        Ok(())
    }
}

fn resolve_storage(service: Option<String>) -> SecureStorage {
    SecureStorage::new(service.unwrap_or_else(|| DEFAULT_SERVICE.to_string()))
}

#[tauri::command]
pub(super) fn storage_set(
    service: Option<String>,
    key: String,
    value: String,
) -> Result<(), String> {
    resolve_storage(service).set(&key, &value)
}

#[tauri::command]
pub(super) fn storage_get(service: Option<String>, key: String) -> Result<Option<String>, String> {
    resolve_storage(service).get(&key)
}

#[tauri::command]
pub(super) fn storage_exists(service: Option<String>, key: String) -> Result<bool, String> {
    resolve_storage(service).exists(&key)
}

#[tauri::command]
pub(super) fn storage_delete(service: Option<String>, key: String) -> Result<(), String> {
    resolve_storage(service).delete(&key)
}

#[tauri::command]
pub(super) fn storage_replace(
    service: Option<String>,
    key: String,
    value: String,
) -> Result<Option<String>, String> {
    resolve_storage(service).replace(&key, &value)
}

#[tauri::command]
pub(super) fn storage_set_json(
    service: Option<String>,
    key: String,
    value: serde_json::Value,
) -> Result<(), String> {
    resolve_storage(service).set_json(&key, &value)
}

#[tauri::command]
pub(super) fn storage_get_json(
    service: Option<String>,
    key: String,
) -> Result<Option<serde_json::Value>, String> {
    resolve_storage(service).get_json(&key)
}

#[tauri::command]
pub(super) fn storage_set_many(
    service: Option<String>,
    entries: Vec<(String, String)>,
) -> Result<(), String> {
    resolve_storage(service).set_many(&entries)
}

#[tauri::command]
pub(super) fn storage_delete_many(
    service: Option<String>,
    keys: Vec<String>,
) -> Result<(), String> {
    resolve_storage(service).delete_many(&keys)
}

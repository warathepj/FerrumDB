use anyhow::Result;
use std::cmp::PartialEq;
use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::io::{BufRead, BufReader};
use serde_derive::{Deserialize, Serialize};

/** Command types for the key-value database */
#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub enum Command {
    Set { key: String, value: String },
    Delete { key: String },
}

/** In-memory Key-Value Database with persistent storage support */
pub struct Database {
    store: HashMap<String, String>,
    log_path: String,
}

/** Persistent log entry */
#[derive(Debug, Serialize, Deserialize)]
enum LogEntry {
    Set { key: String, value: String },
    Delete { key: String },
}

impl Database {
    /** Create a new empty database at the given path */
    pub fn new(path: &str) -> Self {
        if let Some(parent) = std::path::Path::new(path).parent() {
            let _ = fs::create_dir_all(parent);
        }
        let _ = fs::File::create(path);
        Database {
            store: HashMap::new(),
            log_path: path.to_string(),
        }
    }

    /** Open existing database and recover state from log file */
    pub fn open(path: &str) -> Result<Self> {
        if let Some(parent) = std::path::Path::new(path).parent() {
            fs::create_dir_all(parent)?;
        }

        let mut db = Database {
            store: HashMap::new(),
            log_path: path.to_string(),
        };

        // Recover state from existing log file
        db.recover()?;

        Ok(db)
    }

    /** Recover state from log file */
    fn recover(&mut self) -> Result<()> {
        if !std::path::Path::new(&self.log_path).exists() {
            // No log file, start fresh
            return Ok(());
        }

        let file = fs::File::open(&self.log_path)?;
        let reader = BufReader::new(file);

        for line in reader.lines() {
            let line = line?;
            if line.trim().is_empty() {
                continue;
            }

            // Parse log entry
            let entry: LogEntry = match serde_json::from_str(&line) {
                Ok(e) => e,
                Err(_) => {
                    // Skip corrupted lines, continue recovery
                    continue;
                }
            };

            match entry {
                LogEntry::Set { key, value } => {
                    self.store.insert(key, value);
                }
                LogEntry::Delete { key } => {
                    self.store.remove(&key);
                }
            }
        }

        Ok(())
    }

    /** Set a key-value pair, also appends to log file */
    pub fn set(&mut self, key: String, value: String) -> Result<()> {
        let entry = serde_json::to_string(&LogEntry::Set { key: key.clone(), value: value.clone() })?;
        self.store.insert(key, value);

        // Append to log file
        let mut file = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.log_path)?;
        writeln!(file, "{}", entry)?;

        Ok(())
    }

    /** Get a value by key, returns None if key doesnt exist */
    pub fn get(&self, key: &str) -> Option<&String> {
        self.store.get(key)
    }

    /** Delete a key, also appends to log file */
    pub fn delete(&mut self, key: &str) -> Result<()> {
        if self.store.remove(key).is_some() {
            // Append to log file
            let entry = serde_json::to_string(&LogEntry::Delete { key: key.to_string() })?;
            let mut file = fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(&self.log_path)?;
            writeln!(file, "{}", entry)?;

            Ok(())
        } else {
            Err(anyhow::anyhow!("Key not found: {}", key))
        }
    }

    /** Check if a key exists */
    pub fn exists(&self, key: &str) -> bool {
        self.store.contains_key(key)
    }

    /** Get the number of entries */
    pub fn len(&self) -> usize {
        self.store.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_database() {
        let db = Database::new("/workspaces/FerrumDB/rust-db/data/test.log");
        assert_eq!(db.len(), 0);
        // Clean up
        let _ = fs::remove_file("/workspaces/FerrumDB/rust-db/data/test.log");
    }

    #[test]
    fn test_set_and_get() {
        let mut db = Database::new("/workspaces/FerrumDB/rust-db/data/test.log");
        db.set("username".to_string(), "alice".to_string());
        assert_eq!(db.get("username"), Some(&"alice".to_string()));
        let _ = fs::remove_file("/workspaces/FerrumDB/rust-db/data/test.log");
    }

    #[test]
    fn test_overwrite_key() {
        let mut db = Database::new("/workspaces/FerrumDB/rust-db/data/test.log");
        db.set("key".to_string(), "first".to_string());
        db.set("key".to_string(), "second".to_string());
        assert_eq!(db.get("key"), Some(&"second".to_string()));
        assert_eq!(db.len(), 1);
        let _ = fs::remove_file("/workspaces/FerrumDB/rust-db/data/test.log");
    }

    #[test]
    fn test_delete_key() {
        let mut db = Database::new("/workspaces/FerrumDB/rust-db/data/test.log");
        db.set("key1".to_string(), "value1".to_string());
        db.set("key2".to_string(), "value2".to_string());
        db.delete("key1").unwrap();
        assert!(!db.exists("key1"));
        assert!(db.exists("key2"));
        assert_eq!(db.len(), 1);
        let _ = fs::remove_file("/workspaces/FerrumDB/rust-db/data/test.log");
    }

    #[test]
    fn test_get_nonexistent_key() {
        let db = Database::new("/workspaces/FerrumDB/rust-db/data/test.log");
        assert!(db.get("nonexistent").is_none());
        let _ = fs::remove_file("/workspaces/FerrumDB/rust-db/data/test.log");
    }

    #[test]
    fn test_exists_key() {
        let mut db = Database::new("/workspaces/FerrumDB/rust-db/data/test.log");
        assert!(!db.exists("key"));
        db.set("key".to_string(), "value".to_string());
        assert!(db.exists("key"));
        let _ = fs::remove_file("/workspaces/FerrumDB/rust-db/data/test.log");
    }

    #[test]
    fn test_persistent_storage() {
        // Create database, write data, close, reopen, verify data persists
        {
            let mut db = Database::open("/workspaces/FerrumDB/rust-db/data/persist.log").unwrap();
            db.set("username".to_string(), "alice".to_string());
            db.set("age".to_string(), "30".to_string());
        }

        // Reopen and verify data persists
        let db = Database::open("/workspaces/FerrumDB/rust-db/data/persist.log").unwrap();
        assert_eq!(db.get("username"), Some(&"alice".to_string()));
        assert_eq!(db.get("age"), Some(&"30".to_string()));
        assert_eq!(db.len(), 2);

        let _ = fs::remove_file("/workspaces/FerrumDB/rust-db/data/persist.log");
    }

    #[test]
    fn test_persistent_delete() {
        // Write data, delete, close, reopen, verify deletion persists
        {
            let mut db = Database::open("/workspaces/FerrumDB/rust-db/data/delete.log").unwrap();
            db.set("username".to_string(), "alice".to_string());
            db.delete("username").unwrap();
        }

        // Reopen and verify deletion persists
        let db = Database::open("/workspaces/FerrumDB/rust-db/data/delete.log").unwrap();
        assert!(db.get("username").is_none());
        let _ = fs::remove_file("/workspaces/FerrumDB/rust-db/data/delete.log");
    }

    #[test]
    fn test_command_serialize_deserialize() {
        let set_cmd = Command::Set { key: "username".to_string(), value: "alice".to_string() };
        let serialized = serde_json::to_string(&set_cmd).unwrap();
        assert!(serialized.contains("username"));
        assert!(serialized.contains("alice"));

        let deserialized: Command = serde_json::from_str(&serialized).unwrap();
        assert_eq!(deserialized, Command::Set { key: "username".to_string(), value: "alice".to_string() });

        let del_cmd = Command::Delete { key: "username".to_string() };
        let serialized_del = serde_json::to_string(&del_cmd).unwrap();
        assert!(serialized_del.contains("Delete"));

        let deserialized_del: Command = serde_json::from_str(&serialized_del).unwrap();
        assert_eq!(deserialized_del, Command::Delete { key: "username".to_string() });
    }
}

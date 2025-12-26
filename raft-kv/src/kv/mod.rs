use std::collections::HashMap;

use crate::{Index, LogEntry};

pub struct KvServer {
    store: HashMap<Vec<u8>, Vec<u8>>,
    last_applied: Index,
}

impl KvServer {
    pub fn new() -> Self { Self { store: HashMap::new(), last_applied: 0 } }

    /// Apply a log entry encoded as a simple text command: "put k v" or "del k" or "get k".
    /// Returns the optional value for read operations.
    pub fn apply(&mut self, entry: &LogEntry) -> Option<Vec<u8>> {
        self.last_applied = entry.index;
        match parse_command(&entry.command) {
            Command::Put(k, v) => {
                self.store.insert(k, v);
                None
            }
            Command::Get(k) => self.store.get(&k).cloned(),
            Command::Delete(k) => {
                self.store.remove(&k);
                None
            }
        }
    }

    pub fn put(&mut self, key: Vec<u8>, val: Vec<u8>) -> Index {
        let idx = self.last_applied + 1;
        let entry = LogEntry { term: 0, index: idx, command: encode_put(&key, &val) };
        self.apply(&entry);
        idx
    }

    pub fn get(&self, key: Vec<u8>) -> Option<Vec<u8>> { self.store.get(&key).cloned() }

    pub fn delete(&mut self, key: Vec<u8>) -> Index {
        let idx = self.last_applied + 1;
        let entry = LogEntry { term: 0, index: idx, command: encode_delete(&key) };
        self.apply(&entry);
        idx
    }
}

enum Command {
    Put(Vec<u8>, Vec<u8>),
    Get(Vec<u8>),
    Delete(Vec<u8>),
}

fn parse_command(cmd: &[u8]) -> Command {
    let parts: Vec<&[u8]> = cmd.split(|b| *b == b' ').collect();
    match parts.as_slice() {
        [b"put", key, val] => Command::Put((*key).to_vec(), (*val).to_vec()),
        [b"del", key] => Command::Delete((*key).to_vec()),
        [b"get", key] => Command::Get((*key).to_vec()),
        _ => Command::Get(Vec::new()), // default no-op for malformed; keeps server total.
    }
}

fn encode_put(key: &[u8], val: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(4 + key.len() + val.len());
    out.extend_from_slice(b"put ");
    out.extend_from_slice(key);
    out.push(b' ');
    out.extend_from_slice(val);
    out
}

fn encode_delete(key: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(4 + key.len());
    out.extend_from_slice(b"del ");
    out.extend_from_slice(key);
    out
}

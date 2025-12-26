use crate::{Index, LogEntry, Term};

pub trait LogStorage {
    fn read(&self, index: Index) -> Option<LogEntry>;
    fn write(&mut self, entry: LogEntry);
    fn truncate_suffix(&mut self, index: Index);
    fn compact(&mut self, up_to: Index);
    fn len(&self) -> Index;
    fn first_index(&self) -> Index;
}

pub struct Log<S: LogStorage> {
    storage: S,
    last_snapshot_index: Index,
    last_snapshot_term: Term,
}

impl<S: LogStorage> Log<S> {
    pub fn new(storage: S) -> Self {
        Self { storage, last_snapshot_index: 0, last_snapshot_term: 0 }
    }

    pub fn append(&mut self, entry: LogEntry) {
        self.storage.write(entry);
    }

    pub fn at(&self, index: Index) -> Option<LogEntry> {
        self.storage.read(index)
    }

    pub fn last_index(&self) -> Index {
        self.storage.len()
    }

    pub fn last_term(&self) -> Term {
        let li = self.last_index();
        if li == 0 { 0 } else { self.at(li).map(|e| e.term).unwrap_or(0) }
    }

    pub fn term_at(&self, index: Index) -> Term {
        if index == 0 { return 0; }
        if index == self.last_snapshot_index {
            return self.last_snapshot_term;
        }
        self.at(index).map(|e| e.term).unwrap_or(0)
    }

    pub fn snapshot(&mut self, index: Index, term: Term) {
        if index <= self.last_snapshot_index { return; }
        self.last_snapshot_index = index;
        self.last_snapshot_term = term;
        // Drop log entries that are now covered by the snapshot
        self.storage.compact(index);
    }

    pub fn truncate_and_append(&mut self, from_index: Index, entries: &[LogEntry]) {
        if from_index <= self.last_index() {
            self.storage.truncate_suffix(from_index - 1);
        }
        for e in entries {
            self.storage.write(e.clone());
        }
    }

    pub fn first_index(&self) -> Index {
        self.storage.first_index()
    }

    pub fn last_snapshot(&self) -> (Index, Term) {
        (self.last_snapshot_index, self.last_snapshot_term)
    }

    pub fn matches(&self, index: Index, term: Term) -> bool {
        if index == 0 { return true; }
        if index == self.last_snapshot_index { return term == self.last_snapshot_term; }
        self.at(index).map(|e| e.term == term).unwrap_or(false)
    }
}

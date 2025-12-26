use crate::{Index, LogEntry};

pub struct MemoryLogStorage {
    base_index: Index,
    entries: Vec<LogEntry>,
}

impl MemoryLogStorage {
    pub fn new() -> Self { Self { base_index: 0, entries: Vec::new() } }
}

impl super::raft::log::LogStorage for MemoryLogStorage {
    fn read(&self, index: Index) -> Option<LogEntry> {
        if index == 0 || index <= self.base_index { return None; }
        let offset = index - self.base_index - 1;
        self.entries.get(offset as usize).cloned()
    }
    fn write(&mut self, entry: LogEntry) { self.entries.push(entry); }
    fn truncate_suffix(&mut self, index: Index) {
        if index <= self.base_index {
            self.entries.clear();
            return;
        }
        let keep = (index - self.base_index) as usize;
        self.entries.truncate(keep);
    }
    fn compact(&mut self, up_to: Index) {
        if up_to <= self.base_index { return; }
        let drain_to = usize::min(self.entries.len(), (up_to - self.base_index) as usize);
        self.entries.drain(0..drain_to);
        self.base_index = up_to;
    }
    fn len(&self) -> Index { self.base_index + self.entries.len() as Index }
    fn first_index(&self) -> Index { self.base_index + 1 }
}

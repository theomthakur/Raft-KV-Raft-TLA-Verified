pub mod raft;
pub mod kv;
pub mod storage;
pub mod transport;

pub type Term = u64;
pub type Index = u64;
pub type NodeId = u64;

#[derive(Debug, Clone)]
pub struct LogEntry {
    pub term: Term,
    pub index: Index,
    pub command: Vec<u8>,
}

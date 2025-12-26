use raft_kv::{storage::MemoryLogStorage, raft::{self, log::Log}, transport::NoopTransport};

fn main() {
    let storage = MemoryLogStorage::new();
    let log = Log::new(storage);
    let transport = NoopTransport;
    let node = raft::RaftNode {
        id: 1,
        role: raft::Role::Follower,
        current_term: 0,
        voted_for: None,
        log,
        commit_index: 0,
        last_applied: 0,
        peers: vec![],
        transport,
        election_elapsed: 0,
        election_timeout: 10,
        heartbeat_elapsed: 0,
        heartbeat_interval: 3,
    };
    println!("Raft node started: id={} role={:?}", node.id, node.role);
}

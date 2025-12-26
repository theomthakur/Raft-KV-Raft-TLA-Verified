use raft_kv::{storage::MemoryLogStorage, raft::{self, log::Log}};
use raft_kv::kv::KvServer;

#[test]
fn can_create_node() {
    let storage = MemoryLogStorage::new();
    let log = Log::new(storage);
    let transport = raft_kv::transport::NoopTransport;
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
    assert_eq!(node.id, 1);
}

#[test]
fn vote_granting_up_to_date_candidate() {
    let storage = MemoryLogStorage::new();
    let log = Log::new(storage);
    let transport = raft_kv::transport::NoopTransport;
    let mut node = raft::RaftNode {
        id: 2,
        role: raft::Role::Follower,
        current_term: 0,
        voted_for: None,
        log,
        commit_index: 0,
        last_applied: 0,
        peers: vec![1],
        transport,
        election_elapsed: 0,
        election_timeout: 10,
        heartbeat_elapsed: 0,
        heartbeat_interval: 3,
    };
    let rv = raft::RequestVote { term: 1, candidate_id: 1, last_log_index: 0, last_log_term: 0 };
    let resp = node.handle_request_vote(rv).unwrap();
    assert!(resp.vote_granted);
}

#[test]
fn append_entries_replication_and_commit() {
    let storage = MemoryLogStorage::new();
    let log = Log::new(storage);
    let transport = raft_kv::transport::NoopTransport;
    let mut follower = raft::RaftNode {
        id: 2,
        role: raft::Role::Follower,
        current_term: 0,
        voted_for: None,
        log,
        commit_index: 0,
        last_applied: 0,
        peers: vec![1],
        transport,
        election_elapsed: 0,
        election_timeout: 10,
        heartbeat_elapsed: 0,
        heartbeat_interval: 3,
    };
    let entries = vec![raft_kv::LogEntry { term: 1, index: 1, command: b"put k v".to_vec() }];
    let ae = raft::AppendEntries {
        term: 1,
        leader_id: 1,
        prev_log_index: 0,
        prev_log_term: 0,
        entries,
        leader_commit: 1,
    };
    let resp = follower.handle_append_entries(ae).unwrap();
    assert!(resp.success);
    assert_eq!(follower.commit_index, 1);
    assert_eq!(follower.log.last_index(), 1);
}

#[test]
fn apply_committed_updates_kv_state() {
    let storage = MemoryLogStorage::new();
    let log = Log::new(storage);
    let transport = raft_kv::transport::NoopTransport;
    let mut follower = raft::RaftNode {
        id: 2,
        role: raft::Role::Follower,
        current_term: 1,
        voted_for: None,
        log,
        commit_index: 0,
        last_applied: 0,
        peers: vec![1],
        transport,
        election_elapsed: 0,
        election_timeout: 10,
        heartbeat_elapsed: 0,
        heartbeat_interval: 3,
    };
    let entries = vec![raft_kv::LogEntry { term: 1, index: 1, command: b"put k v".to_vec() }];
    let ae = raft::AppendEntries {
        term: 1,
        leader_id: 1,
        prev_log_index: 0,
        prev_log_term: 0,
        entries,
        leader_commit: 1,
    };
    let resp = follower.handle_append_entries(ae).unwrap();
    assert!(resp.success);
    let mut kv = KvServer::new();
    follower.apply_committed(|e| {
        kv.apply(e);
    });
    assert_eq!(kv.get(b"k".to_vec()), Some(b"v".to_vec()));
    assert_eq!(follower.last_applied, 1);
}

#[test]
fn snapshot_compaction_moves_first_index() {
    let storage = MemoryLogStorage::new();
    let mut log = Log::new(storage);
    for i in 1..=5 {
        log.append(raft_kv::LogEntry { term: 1, index: i, command: vec![] });
    }
    log.snapshot(3, 1);
    assert_eq!(log.first_index(), 4);
    assert_eq!(log.last_index(), 5);
    // Entries before snapshot are gone
    assert!(log.at(2).is_none());
    assert!(log.matches(3, 1));
}

#[test]
fn kv_apply_put_get_delete() {
    let mut kv = KvServer::new();
    let idx = kv.put(b"k1".to_vec(), b"v1".to_vec());
    assert_eq!(idx, 1);
    assert_eq!(kv.get(b"k1".to_vec()), Some(b"v1".to_vec()));

    let del_idx = kv.delete(b"k1".to_vec());
    assert_eq!(del_idx, 2);
    assert_eq!(kv.get(b"k1".to_vec()), None);
}

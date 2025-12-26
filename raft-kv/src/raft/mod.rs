use crate::{Index, LogEntry, NodeId, Term};

pub mod log;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Follower,
    Candidate,
    Leader,
}

pub struct RaftNode<S: log::LogStorage, T: crate::transport::Transport> {
    pub id: NodeId,
    pub role: Role,
    pub current_term: Term,
    pub voted_for: Option<NodeId>,
    pub log: log::Log<S>,
    pub commit_index: Index,
    pub last_applied: Index,
    pub peers: Vec<NodeId>,
    pub transport: T,
    pub election_elapsed: u64,
    pub election_timeout: u64,
    pub heartbeat_elapsed: u64,
    pub heartbeat_interval: u64,
}

impl<S: log::LogStorage, T: crate::transport::Transport> RaftNode<S, T> {
    pub fn tick(&mut self) {
        self.election_elapsed += 1;
        self.heartbeat_elapsed += 1;
        match self.role {
            Role::Leader => {
                if self.heartbeat_elapsed >= self.heartbeat_interval {
                    self.heartbeat_elapsed = 0;
                    // In a full implementation, send heartbeats to peers.
                }
            }
            _ => {
                if self.election_elapsed >= self.election_timeout {
                    self.start_election();
                }
            }
        }
    }

    pub fn propose(&mut self, cmd: Vec<u8>) -> Result<Index, String> {
        if self.role != Role::Leader {
            return Err("Not leader".into());
        }
        let index = self.log.last_index() + 1;
        let entry = LogEntry { term: self.current_term, index, command: cmd };
        self.log.append(entry);
        Ok(index)
    }

    pub fn handle_append_entries(&mut self, msg: AppendEntries) -> Result<AppendEntriesResponse, String> {
        if msg.term < self.current_term {
            return Ok(AppendEntriesResponse { term: self.current_term, success: false, match_index: self.log.last_index() });
        }
        if msg.term > self.current_term {
            self.current_term = msg.term;
            self.become_follower();
        }
        self.election_elapsed = 0;

        let (snap_idx, snap_term) = self.log.last_snapshot();
        let first_index = self.log.first_index();

        // Log consistency check
        if msg.prev_log_index > 0 {
            // Leader is behind our snapshot; reject so it can send snapshot.
            if msg.prev_log_index < snap_idx {
                return Ok(AppendEntriesResponse { term: self.current_term, success: false, match_index: self.log.last_index() });
            }
            if msg.prev_log_index == snap_idx && msg.prev_log_term != snap_term {
                return Ok(AppendEntriesResponse { term: self.current_term, success: false, match_index: self.log.last_index() });
            }
            if msg.prev_log_index >= first_index && !self.log.matches(msg.prev_log_index, msg.prev_log_term) {
                return Ok(AppendEntriesResponse { term: self.current_term, success: false, match_index: self.log.last_index() });
            }
        }

        // Append entries with conflict resolution
        if !msg.entries.is_empty() {
            // Truncate conflicts and append new entries starting at prev_log_index+1
            let mut start_index = msg.prev_log_index + 1;
            let mut entries = msg.entries.as_slice();
            if start_index < first_index {
                let skip = (first_index - start_index) as usize;
                if skip >= entries.len() {
                    entries = &[];
                } else {
                    entries = &entries[skip..];
                }
                start_index = first_index;
            }
            // Remove conflicting entries
            let mut to_append: Vec<LogEntry> = Vec::new();
            for (i, e) in entries.iter().enumerate() {
                let idx = start_index + i as u64;
                if let Some(local) = self.log.at(idx) {
                    if local.term != e.term {
                        self.log.truncate_and_append(idx, &entries[i..]);
                        to_append.clear();
                        break;
                    }
                } else {
                    to_append.push(LogEntry { term: e.term, index: idx, command: e.command.clone() });
                }
            }
            for e in to_append { self.log.append(e); }
        }

        if msg.leader_commit > self.commit_index {
            let new_commit = std::cmp::min(msg.leader_commit, self.log.last_index());
            self.commit_index = new_commit;
        }

        Ok(AppendEntriesResponse { term: self.current_term, success: true, match_index: self.log.last_index() })
    }

    pub fn handle_request_vote(&mut self, msg: RequestVote) -> Result<RequestVoteResponse, String> {
        if msg.term < self.current_term {
            return Ok(RequestVoteResponse { term: self.current_term, vote_granted: false });
        }
        if msg.term > self.current_term {
            self.current_term = msg.term;
            self.voted_for = None;
            self.become_follower();
        }

        let up_to_date = {
            let my_last_term = self.log.last_term();
            let my_last_index = self.log.last_index();
            (msg.last_log_term > my_last_term) || (msg.last_log_term == my_last_term && msg.last_log_index >= my_last_index)
        };

        let can_vote = self.voted_for.is_none() || self.voted_for == Some(msg.candidate_id);
        if can_vote && up_to_date {
            self.voted_for = Some(msg.candidate_id);
            self.election_elapsed = 0;
            return Ok(RequestVoteResponse { term: self.current_term, vote_granted: true });
        }
        Ok(RequestVoteResponse { term: self.current_term, vote_granted: false })
    }

    /// Apply all committed but not-yet-applied entries via the provided closure.
    pub fn apply_committed<F>(&mut self, mut apply: F)
    where
        F: FnMut(&LogEntry),
    {
        let first = self.log.first_index();
        if self.last_applied + 1 < first {
            // Skip ahead if a snapshot already covered earlier entries.
            self.last_applied = first - 1;
        }

        loop {
            let next = self.last_applied + 1;
            if next > self.commit_index {
                break;
            }
            if let Some(entry) = self.log.at(next) {
                apply(&entry);
                self.last_applied = next;
            } else {
                let (snap_idx, _snap_term) = self.log.last_snapshot();
                if next <= snap_idx {
                    // Entry was compacted into snapshot; fast-forward.
                    self.last_applied = snap_idx;
                    continue;
                }
                break;
            }
        }
    }

    fn start_election(&mut self) {
        self.role = Role::Candidate;
        self.current_term += 1;
        self.voted_for = Some(self.id);
        self.election_elapsed = 0;
        // In a full implementation, we would send RequestVote RPCs to peers.
    }

    fn become_follower(&mut self) { self.role = Role::Follower; }
    #[allow(dead_code)]
    fn become_leader(&mut self) { self.role = Role::Leader; self.heartbeat_elapsed = 0; }
}

pub struct AppendEntries {
    pub term: Term,
    pub leader_id: NodeId,
    pub prev_log_index: Index,
    pub prev_log_term: Term,
    pub entries: Vec<LogEntry>,
    pub leader_commit: Index,
}

pub struct RequestVote {
    pub term: Term,
    pub candidate_id: NodeId,
    pub last_log_index: Index,
    pub last_log_term: Term,
}

pub struct AppendEntriesResponse {
    pub term: Term,
    pub success: bool,
    pub match_index: Index,
}

pub struct RequestVoteResponse {
    pub term: Term,
    pub vote_granted: bool,
}

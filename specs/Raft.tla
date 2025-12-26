------------------------------ MODULE Raft ------------------------------
EXTENDS Naturals, Sequences

(******************************************************************)
(* Simplified Raft model skeleton                                 *)
(******************************************************************)

CONSTANTS N \* number of nodes

\* State variables
VARIABLES nodes, logs, terms, roles, commitIndex

\* Roles: Follower/Candidate/Leader encoded as strings for simplicity
RoleSet == {"Follower", "Candidate", "Leader"}

\* Invariants (Safety)
LogMatching == \A i \in 1..N: \A j,k \in DOMAIN logs[i]:
  (logs[i][j].term = logs[i][k].term) /\ (j = k)

StateMachineSafety == \A i \in 1..N: commitIndex[i] <= Len(logs[i])

LeaderCompleteness == TRUE \* placeholder; refine with proper constraints

Inv == LogMatching /\ StateMachineSafety /\ LeaderCompleteness

Init == /\ roles \in [1..N -> RoleSet]
        /\ terms \in [1..N -> 0]
        /\ logs \in [1..N -> << >>]
        /\ commitIndex \in [1..N -> 0]

Next == UNCHANGED << nodes, logs, terms, roles, commitIndex >> \* to be refined

Spec == Init /\ [][Next]_<< nodes, logs, terms, roles, commitIndex >>

THEOREM Safety == Spec => []Inv

=============================================================================

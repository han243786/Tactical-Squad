# Topology Task Card

Use this before starting a non-trivial task.

```text
work_mode: advance
reason: 用户要求为第八北极星指定具体且艰难的目标；本轮只收束 L8 的 hard purpose goals，不实现代码，也不宣称 L8 已达成。
allowed_scope: docs/topological-governance/CURRENT_CURSOR.yaml, docs/topological-governance/GOVERNANCE_RULES.md, docs/topological-governance/PROJECT_TOPOLOGY.md, docs/topological-governance/TOPOLOGY_TASK_CARD.md, docs/topological-governance/TOPOLOGY_CLOSEOUT.md, docs/topological-governance/topology-ledger.ndjson

parent_node: governance_system
affected_child_nodes: L8 hard purpose goals, L8 concrete completion targets, L8 hard content minimums, L8 autonomous pressure target, L8 audio ui placeholder target, L8 release candidate target
changed_edges: governance rules add concrete hard purpose goals under L8 Complete Game Envelope; PROJECT_TOPOLOGY records numeric L8 target minimums for future implementation cursors; L8_COMPLETE_GAME_OK must report the hard purpose matrix before L8 can be claimed achieved
public_methods_or_ports: none; this is a governance definition cursor
state_or_side_effects: no runtime state changed; future L8 implementation must prove victory/failure paths, 30-minute human path, 40-event automated transcript, three-act structure, content minimums, strategic pressure, audio/UI placeholders, persistence checkpoints, and release readiness

full_tree_paths: docs/topological-governance/CURRENT_CURSOR.yaml, docs/topological-governance/GOVERNANCE_RULES.md, docs/topological-governance/PROJECT_TOPOLOGY.md, docs/topological-governance/TOPOLOGY_TASK_CARD.md, docs/topological-governance/TOPOLOGY_CLOSEOUT.md, docs/topological-governance/topology-ledger.ndjson
module_tree_nodes: governance_system
legacy_paths: none

gates: check-topological-governance.ps1 -ProjectRoot . -Strict; check-topology-cursor.ps1 -ProjectRoot .; check-topology-ledger.ps1 -ProjectRoot .; check-forbidden-sibling-edges.ps1 -ProjectRoot .
exit_gate: L8 hard purpose goals are documented in governance rules and project topology; current cursor and ledger point future implementation toward the hard purpose matrix; docs explicitly keep L8 unachieved until L8_COMPLETE_GAME_OK and all human/content/audio-ui/release gates pass.
rollback: revert CURSOR-0078 edits in the listed governance files and remove the matching ledger row.
```

## Mode Choices

| Mode | Use When |
| --- | --- |
| `refactor` | behavior should stay equivalent |
| `advance` | new capability, route, schema, event, API, UI surface, or module is added |
| `aspect_polish` | a horizontal slice is isolated, forked, optimized, and cut over |
| `doc_debt_cleanup` | stale paths or old docs are repaired without feature work |

## Quick Closeout

```text
topology_closeout:
  mode: advance
  parent: governance_system
  nodes_changed: L8 hard purpose goals, L8 concrete completion targets, L8 hard content minimums, L8 autonomous pressure target, L8 audio ui placeholder target, L8 release candidate target
  edges_changed: L8_COMPLETE_GAME_OK must report the hard purpose matrix; project topology records numeric target minimums
  public_surface: none
  full_tree: docs/topological-governance/
  module_tree: governance_system
  gates: L4 governance checks
  old_paths: none
  result: closed
  next: open L8 implementation cursor for hard-purpose delivery slices
```

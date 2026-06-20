# Topology Closeout

Use this at the end of every topology-aware task.

```text
topology_closeout:
  mode: advance
  parent: governance_system
  nodes_changed: L8 hard purpose goals; L8 concrete completion targets; L8 hard content minimums; L8 autonomous pressure target; L8 audio ui placeholder target; L8 release candidate target
  edges_changed: governance rules add concrete hard purpose goals under L8 Complete Game Envelope; PROJECT_TOPOLOGY records numeric L8 target minimums for future implementation cursors; L8_COMPLETE_GAME_OK must report the hard purpose matrix before L8 can be claimed achieved
  public_surface: none; no runtime APIs, commands, save formats, or game controls changed in this cursor
  state_or_side_effects: governance docs now require L8 to prove specific hard goals, including victory/failure paths, 30-minute human path, 40-event automated transcript, three-act structure, 12 strategic turns, content minimums, survival/economy pressure, audio/UI placeholder discipline, five save point classes, and release readiness
  full_tree: GOVERNANCE_RULES.md adds L8 hard purpose goals; PROJECT_TOPOLOGY.md records the hard purpose matrix; CURRENT_CURSOR.yaml, TOPOLOGY_TASK_CARD.md, TOPOLOGY_CLOSEOUT.md, and topology-ledger.ndjson record CURSOR-0078
  module_tree: governance_system remains the only parent node touched; no sibling module communication edge is introduced
  contracts: future L8 implementation must report the hard purpose matrix inside L8_COMPLETE_GAME_OK and keep L8 unachieved until automatic, human, content, audio/UI placeholder, release, Rust, and governance gates pass
  tests_or_smoke: check-topological-governance.ps1 -ProjectRoot . -Strict ok; check-topology-cursor.ps1 -ProjectRoot . ok; check-topology-ledger.ps1 -ProjectRoot . ok; check-forbidden-sibling-edges.ps1 -ProjectRoot . ok
  old_paths: none
  result: closed
  next: open implementation cursor for L8 hard-purpose delivery slices; begin with l8_complete_game_smoke hard purpose matrix, content catalog audit, strategic pressure evidence, audio/UI placeholder manifest, complete persistence checkpoints, and release readiness report
```

## Result Rules

`result` must be one of:

- `closed`
- `closed_with_debt`
- `blocked`
- `needs_mode_jump`

## Minimum Quality Line

```text
quality_speed_guard:
  mode_entry_checked: yes
  topology_scope_respected: yes
  no_new_doc_debt: yes
  lightweight_not_abused: yes, standard depth used because this cursor changes the north-star target contract and governance topology but does not touch runtime code or persistence
```

# Claude 4 handoff

**Branch:** `claude-4-aircraft-sync`, from `claude-3-networking` at a6d2282. Latest code commit: b725586 (tests). The docs commit follows it; use `git log -1`. Not merged.

## Completed
Fixes listed under "Fixed in this stage" in `AIRCRAFT_SYNC.md`, plus tests and documents.

## Incomplete
See "Not done" in `AIRCRAFT_SYNC.md`. Nothing was run on Windows or in a simulator.

## Interfaces
- **Sync** (`definitions.rs`): `get_sync`, `get_all_current`, `on_receive_data`, `step`, `reset_sync`, `on_control_change`, `has_control`, `get_next_pending_action`.
- **Definitions:** `load_config(path)`, `load_config_from_bytes(bytes)`, `get_buffer_bytes`, `get_number_avars/lvars/events`.
- **Network:** `program/sync.rs` (send), `program/network.rs` (receive, `Ready`, `TransferControl`).
- **SimConnect:** `program/simconnect.rs` dispatches to `process_sim_object_data`, `process_client_data`, `process_event_data`; `on_connected`.

## GUI requirements (not implemented)
- Say when the chosen profile has a missing include or fails to load; today a skipped include only appears in the log.
- Show profile support level from `AIRCRAFT_COMPATIBILITY.md` without implying it was tested.
- Tell users to reconnect after changing aircraft.

## Testing requirements
Run the manual list in `SYNC_TESTING.md` plus `NETWORK_TESTING.md`.

## Known bugs
- Three LatinVFR legacy profiles include a file that does not exist and so sync little.
- Pending local changes can be lost on a control transfer.
- A numeric change within one second of a remote write can be suppressed.

## Next steps
1. Build on Windows against the real SimConnect and fix any compile issues.
2. Verify bool/i32 writes and switch behaviour in the simulator.
3. Add SimConnect system events for aircraft and flight changes, then call `reset_sync` and prompt for reload.
4. Only reset sync state on a real ownership change.
5. Decide what to do about the LatinVFR include.
6. GUI items above.

## Continuation prompt
> You are Claude 5 on FlightSync. Check out `claude-4-aircraft-sync`, read `docs/CLAUDE_4_HANDOFF.md`, `CLAUDE_3_HANDOFF.md` and `PROGRESS.md`. Do not modify master. Start with the GUI requirements and the Windows build, and do not claim simulator testing you have not done.

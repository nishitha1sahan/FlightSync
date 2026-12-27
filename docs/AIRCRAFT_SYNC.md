# Aircraft synchronization

The engine is the existing YourControls one, extended in place. No new engine, protocol or YAML schema.

## Pieces (`src/yourcontrols/src`)
| File | Role |
|---|---|
| `definitions.rs` | Loads profiles, detects changes, applies received values |
| `syncdefs.rs` | Turns a new value into simulator events (toggle, set, step) |
| `varreader.rs`, `sync/transfer.rs` | SimConnect variables and L: variables |
| `sync/gaugecommunicator.rs` | WASM gauge link and interpolation |
| `sync/jscommunicator.rs` | Panel interaction events over WebSocket |
| `sync/freezer.rs`, `corrector.rs` | Freezes the non-flying aircraft's position |
| `sync/echo.rs` | Stops applied values being sent back |
| `sync/incoming.rs` | Checks data received from other participants |

## Outgoing
1. The simulator, gauge or panel reports a change.
2. Echoes, ignored variables and `update_every` throttling are handled.
3. `get_sync(permission)` drops what this pilot may not send and splits reliable from unreliable data.
4. `program/sync.rs` sends it with `TransferClient::update`.

## Incoming
`program/network.rs` calls `on_receive_data(conn, data, time, permission)`, where `permission` describes the **sender**. It sanitizes, filters by the sender's rights, then queues events and applies variables.

## Who may send
| Category | Allowed sender |
|---|---|
| `shared` | anyone |
| `master` (flight controls and other flying-pilot state) | holder of control |
| `server` | host |
| `init` | never in ongoing updates; only in the initial snapshot |
| no category (panel events, time) | anyone |

Observers are dropped before the engine. Ownership itself is Claude 3's protocol and is unchanged.

## Initial and late-joiner sync
After 3 seconds a client sends `Ready`. The holder of control answers with `get_all_current()`: every known variable except ignored ones. The host also sends the definitions and the time. The snapshot has no interaction events, so state reachable only through events is not restored.

## Feedback loops
A value applied from the network is remembered for one second. A local report of that variable in that time is treated as an echo. For true/false variables the opposite value is let through, so a pilot switching straight back is not lost. For numbers, a real change made within that second is still suppressed until the variable changes again.

## Fixed in this stage
- Bool and integer SimVars were written with the wrong size. This affects 131 FS2020 and 9 FS2024 profiles. **Needs a simulator check.**
- Echo suppression swallowed genuine switch reversals.
- `update_every` could drop the final value.
- A condition could change which pilot may send a variable.
- A repeated switch entry could toggle twice.
- Bad definitions and short names could panic; circular includes recursed forever.
- Received events could carry extra calculator code, non-finite numbers, or grow the queue without limit.
- Definitions sent by a host could make the client open local files.

No shipped profile currently triggers the `update_every` or condition problems.

## Not done
- No detection of aircraft change or new flight. Disconnect and reconnect after changing aircraft.
- No periodic reconciliation or resync after packet loss beyond reliable delivery.
- `reset_sync` runs on each control transfer (twice for a client) and can discard a pending local change.
- The array count and units arguments of `set_data_on_sim_object` look suspicious; left unchanged.
- Very long strings in host-supplied definitions can still exceed buffers in `gaugecommunicator.rs`.
- Interpolation is limited to 100 mappings.
- Two aircraft whose own logic disagree about a shared switch could flip it back and forth.
- Freeze data is sent but the receiver does not use the corrector values.

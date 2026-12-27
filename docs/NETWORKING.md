# Networking

## Parts
| Path | Role |
|---|---|
| `src/yourcontrols-net` | Transport (`messages.rs`), host (`server.rs`), joiner (`client.rs`), ownership rules (`session.rs`), `TransferClient` trait (`util.rs`) |
| `src/yourcontrols-server` | Cloud server: rendezvous (session codes, hole punching) and relay hoster |
| `src/yourcontrols-types` | `AllNeedSync`, the state carried by `Update` |
| `src/yourcontrols/src/program/network.rs` | Applies received messages to the app and simulator |

`src/yourcontrols-hoster` is not used by this work and did not build before it (`rmp` version conflict).

## Modes
- **Direct:** the host runs `Server` on a UDP port (optional UPnP); joiners run `Client` against the address.
- **Cloud Host (hole punching):** the rendezvous server gives the host a session code and introduces joiners to it.
- **Relay:** all participants run `Client` against the cloud hoster; the first one becomes session host.

## Threading
Each `Server` or `Client` runs one `std::thread` that polls a non-blocking UDP socket every 5 ms. It talks to the app through `crossbeam` channels. There is no async runtime. Dropping the object ends its thread.

## Connection lifecycle
The library reports events; there is no state enum.

| State | Signal |
|---|---|
| Connecting | `start*` returned `Ok` |
| Connected | `Event::ConnectionEstablished` |
| Synchronizing | App: 3 s delay, then `Ready`; the control holder replies with a full `Update` |
| Active | `Update` messages flow |
| Failed | `UnablePunchthrough` (after 5 attempts), `SessionIdFetchFailed` |
| Disconnected | `ConnectionLost(reason)` |

Liveness: application `Heartbeat` every 0.5 s; a peer is dropped after `conn_timeout` seconds of silence (default 5). `Disconnect` reports a deliberate exit at once. **There is no automatic reconnection.**

## Control ownership
One owner of the flight controls, held by the server.

- The session host may move control to any participant.
- Another participant may give control away only if they hold it, and may take it only for themselves.
- Observers cannot request changes (the host can still assign them control).
- The server sends the result to everyone, including the requester, with `from` set to the previous owner.
- A refused requester receives a correction naming the real owner.
- If the owner leaves a direct session, control returns to the host. On the cloud hoster it passes to another participant.

Which cockpit variables each participant may send is a separate rule (`SyncPermission` in `definitions.rs`).

## Configuration
No settings were added. `config.json`: `conn_timeout`, `port` (default 25071), `ip`, `name`. Build time: `SERVER_HOSTNAME` and `SERVER_PORT` in `.env`. Cloud server: see its `.env.example`.

## Performance
Not measured. Update frequency follows the app's main loop and is not configurable. The app receives RTT and loss through `Event::Metrics`.

## Dependencies added
None.

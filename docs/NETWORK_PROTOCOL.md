# Network protocol

## Encoding
`Payloads` → MessagePack → zstd → `PayloadWrapper { data, size }` → MessagePack → laminar UDP. A declared size over 8 MiB is refused.

Variants are identified by name in `rmp-serde`'s default encoding. New variants are still added at the end.

## Compatibility
`InitHandshake.version` is the app version. A direct host requires an exact match; the cloud hoster requires `MINIMUM_VERSION` or newer. There is no separate protocol version.

`Disconnect` is new. Older builds fail to decode it and ignore it, so they fall back to the timeout. Old and new builds with the same version number can connect, but the old side does not have the new checks.

## Messages
Delivery: **RO** reliable ordered, **RU** reliable unordered, **U** unreliable.

| Message | Direction | Delivery | Purpose |
|---|---|---|---|
| `Handshake` | joiner ↔ host | U | Open the path; check session code |
| `RequestHosting` | host → rendezvous | RO | Ask for a session |
| `HostingReceived` | rendezvous → host | RU | Session code |
| `RendezvousHandshake` | joiner → rendezvous | U | Look up a session code |
| `AttemptConnection` | rendezvous → peers | RU | Addresses to try |
| `AttemptHosterConnection` | rendezvous → joiner | RU | Relay address |
| `PeerEstablished` | host → rendezvous | U | Punch succeeded |
| `InitHandshake` | joiner → host | RO | Name and version |
| `InvalidVersion`, `InvalidName` | host → joiner | RU | Refusal |
| `ConnectionDenied` | server → joiner | RU | Refusal with reason |
| `PlayerJoined`, `PlayerLeft` | host → all | RO | Roster |
| `AircraftDefinition` | host → joiner | RO | Definitions for the session |
| `Ready` | joiner → holder | RO | Request initial state |
| `Update` | any → all | U sequenced or RO | Variables and events |
| `TransferControl` | request → server → all | RO | Request and confirmation of ownership |
| `SetObserver`, `SetSelfObserver` | see code | RO / RU | Observer mode |
| `SetHost` | hoster → participant | RU | You are the session host |
| `Heartbeat` | both | RU | Liveness |
| `Disconnect` | leaver → peers | RU | Deliberate exit |

## Sender rules
- `Update`, `Ready`, `TransferControl` and `SetSelfObserver` are accepted only from a joined participant. The name is taken from the connection.
- On the hoster, `AircraftDefinition` and `SetObserver` are accepted only from the session host.
- A connected client ignores packets from anyone but its host and the rendezvous server.
- Names must be 1 to 64 characters.

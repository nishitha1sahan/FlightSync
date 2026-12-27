# Sync testing

## Automated
`cargo test -p yourcontrols`: 21 tests passed on Linux on 2026-12-27, **with stand-in `simconnect`, `web-view` and `rodio` crates** (via `[patch.crates-io]` in a scratch copy, not committed). This checks Rust logic only, not Windows or the simulator. A release build with the same stand-ins finished. A `.env` with `SERVER_HOSTNAME` and `SERVER_PORT` is needed to compile.

Covered: every shipped profile loads and survives the network round trip, invalid and circular definitions, ownership filtering on send, echo suppression, late-joiner snapshot, throttled values, condition categories, duplicate toggles, incoming data checks, typed SimVar writes.

Not covered: aircraft switching (not implemented), received-side ownership filtering against a live connector, unsupported variables in a real simulator, reconciliation (not implemented).

## Manual (two PCs, same aircraft and profile) - none run yet
1. Join late: lights, gear, flaps, autopilot settings match the host.
2. Bool and integer variables apply correctly (the write size fix).
3. Flip a switch and back within one second from each side: both ends agree.
4. Move controls as holder: follower tracks. As non-holder: holder unaffected.
5. Transfer control repeatedly while changing switches: nothing is lost or repeated.
6. Autopilot heading, altitude, speed, vertical speed both directions.
7. Magnetos and master ignition (deduplicated toggle).
8. Leave running 30 minutes: no log flooding, no switch oscillation.
9. Repeat on MSFS 2020 and 2024.

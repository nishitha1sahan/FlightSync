# Network testing

```
cp .env.example .env      # set SERVER_HOSTNAME and SERVER_PORT
cargo test -p yourcontrols-net -p yourcontrols-types -p yourcontrols-server
```

## Results (Linux, rustc 1.100.1, 2026-12-27)
- `yourcontrols-net`: 7 unit and 12 loopback tests passed.
- `yourcontrols-server`: 4 tests passed.
- `yourcontrols-types`: has no tests.
- Repeated 5 times with no failure.
- App: `cargo check --all-targets` passed, and its 4 existing tests and 1 new length-check test passed **with stand-in `simconnect`, `web-view` and `rodio` crates**. This checks types only.

## Not run
Windows build, any simulator test, two computers, real NAT or UPnP, IPv6 (unavailable in the sandbox), the cloud rendezvous flow end to end, packet loss or latency.

## Manual tests before release
1. Direct: host and join on two PCs; switch control both ways, several times quickly.
2. Both press take control together; both screens must show the same owner.
3. Close the joiner while it holds control; the host regains it at once.
4. Close the host; the joiner reports it within a second or two.
5. Kill either process; the other notices after the timeout.
6. Join a wrong address; an error appears and a second attempt works.
7. Host twice on one port; an error appears, no crash.
8. Repeat 1 to 5 through Cloud Host.
9. Instructor mode and observer toggling.

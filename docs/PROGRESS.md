# Progress

## Claude 3 (networking)
Branch `claude-3-networking`, 2026-12-27.
- Done: transport hardening, session lifecycle, control ownership, tests, docs. Build fix for `on_connected`.
- Added a length check before gauge writes (Claude 2 file).
- Tests: 24 new tests passed on Linux. App checked only against stand-in Windows crates.
- Not done: Windows build, simulator or two-PC test, reconnection, session passwords.
- Details: `CLAUDE_3_HANDOFF.md`.
- Note: the Claude 1 and Claude 2 documents were not in the repository, so their entries are not in this file yet.

## Claude 4 (aircraft synchronization)
Branch `claude-4-aircraft-sync`, 2026-12-27.
- Done: typed SimVar write fix, echo suppression, incoming data checks, throttling and definition loading fixes, tests, docs.
- Tests: `cargo test -p yourcontrols`, 21 passed on Linux with stand-in Windows crates.
- Not done: Windows build, simulator test, aircraft change detection, reconciliation.
- Details: `CLAUDE_4_HANDOFF.md`.

## Claude 5 (integration, interface, packaging)
Branch `claude-5-final-integration`, 2026-12-29.
- Done: new interface, simulator and aircraft status, integration and safety fixes, portable package, CI workflow, documents.
- Windows x64 cross build succeeds. 53 Rust tests (with stand-ins) and 6 interface tests pass.
- Not done: running the executable, MSVC build, CI run, simulator or two-PC test.
- Details: `CLAUDE_5_HANDOFF.md`.

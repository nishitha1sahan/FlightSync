# Claude 5 handoff

**Branch:** `claude-5-final-integration`, from `claude-4-aircraft-sync`. Latest code commit: 47c251e. The documentation commit follows; use `git log -1`. Not merged.

## Where things are
- Completed, incomplete, test results: `FINAL_INTEGRATION_REPORT.md`
- Problems found and fixed: `FINAL_INTEGRATION_AUDIT.md`
- Build and test commands, Windows build status: `BUILDING.md`
- Manual tests: `END_TO_END_TESTING.md`
- Release package: `scripts/package.py` makes `dist/FlightSync-v0.1.0-alpha-windows-x64.zip`. Nothing is published.

## Architecture
`web/*` (page) <-> `app.rs` (JSON messages) <-> `program/app_loop.rs` (commands) / `program/network.rs` (session events) -> `definitions.rs` -> SimConnect. `program/simconnect.rs` reports the simulator and aircraft. `compat.rs` reads support data; `validate.rs` checks input.

To add a status to the interface: a method on `App`, a handler in `main.js`, a case in `scripts/gui_test.py`.

## Known bugs and limits
See "Incomplete" in the report and "Known bugs" in `CLAUDE_4_HANDOFF.md` (the LatinVFR include there is now fixed).

## Next steps
1. Enable GitHub Actions on the repository and run the Build workflow.
2. On a Windows PC, open the zip and check the window renders and buttons work (IE11 engine).
3. Run `END_TO_END_TESTING.md` and record results.
4. Fix what it finds.
5. Settle the gauge source question before any public release.

## Continuation prompt
> Continue FlightSync on `claude-5-final-integration`. Read `docs/CLAUDE_5_HANDOFF.md`. I ran the Windows build and these end-to-end tests: (paste results and log.txt). Fix the failures, run the tests, commit, and update the documents. Do not modify master.

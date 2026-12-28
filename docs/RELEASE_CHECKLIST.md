# Release checklist

Do not publish without the repository owner's approval.

- [ ] CI Windows build and tests pass
- [ ] `END_TO_END_TESTING.md` passed on MSFS 2020
- [ ] Same on MSFS 2024, or 2024 stated as untested
- [ ] Source for `YourControlGauge.wasm` obtained, or the licence question resolved. It is distributed without source, which GPL-3.0 does not allow for new distributors without a way to provide it
- [ ] Right to redistribute `SimConnect.dll` confirmed
- [ ] Decide on the community package name and `manifest.json` version (still YourControls 2.8.12)
- [ ] Remaining `yourcontrols` names in the panel package reviewed
- [ ] Zip built from the tagged commit; tag `v0.1.0-alpha` marked pre-release

## Draft release text
> FlightSync 0.1.0-alpha is an early test build of a shared cockpit tool for Microsoft Flight Simulator, based on YourControls (GPL-3.0). It is experimental. Direct sessions have no password or encryption. Everyone in a session needs this build. See the installation guide.

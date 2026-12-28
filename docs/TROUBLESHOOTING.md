# Troubleshooting

| What you see | What to do |
|---|---|
| Could not connect to SimConnect | Start the simulator and load a flight first |
| Could not connect to the YourControls gauge | Install `community\YourControls` |
| No window, or a DLL error | Install the Visual C++ x64 Redistributable |
| Choose your aircraft before hosting | Pick a definition on the Host screen |
| Connection timed out | Check address, port, firewall, port forwarding; same IP version on both |
| Version mismatch | Everyone needs the same FlightSync build |
| Name refused | Use a different pilot name |
| Some switches do not follow | The definition may not cover them |
| No cloud options | This build has no cloud server |

For a report, turn on detailed logging in Settings, restart, reproduce, and attach `log.txt`. Check it first: it can contain names and addresses.

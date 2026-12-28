# End-to-end testing

**Every test needs real hardware: two Windows PCs, each with the simulator. None has been run.**

Record: date, commit, simulator version, aircraft, both Windows versions.

| # | Steps | Expected | Pass | Fail |
|---|---|---|---|---|
| 1 | Start FlightSync on both | Window opens, "Disconnected", text is readable and buttons work | [ ] | [ ] |
| 2 | Load the same aircraft, then host (PC 1) | Simulator tile shows a name and version; aircraft folder shown | [ ] | [ ] |
| 3 | Check the aircraft choice survives a restart | Same choice preselected | [ ] | [ ] |
| 4 | Host | "Active", host has control | [ ] | [ ] |
| 5 | Join (PC 2) | Connecting, Synchronizing, Active; each sees the other | [ ] | [ ] |
| 6 | Set switches before joining | Joiner's cockpit matches | [ ] | [ ] |
| 7 | Toggle switches both ways, including back within 1 s | Both agree | [ ] | [ ] |
| 8 | Move flight controls as holder, then as non-holder | Follower tracks; non-holder has no effect on holder | [ ] | [ ] |
| 9 | Give Control, Take Control, repeatedly | Exactly one holder, both screens agree | [ ] | [ ] |
| 10 | Lights | Follow | [ ] | [ ] |
| 11 | Autopilot heading, altitude, speed, vertical speed | Follow | [ ] | [ ] |
| 12 | Throttle, mixture, magnetos, master | Follow, no oscillation | [ ] | [ ] |
| 13 | Make joiner an observer, then allow | Changes not sent while observer | [ ] | [ ] |
| 14 | Change aircraft mid-session | Warning appears | [ ] | [ ] |
| 15 | Disconnect joiner holding control | Host regains control | [ ] | [ ] |
| 16 | Close the host window | Joiner is told promptly, its aircraft unfreezes | [ ] | [ ] |
| 17 | Close the simulator mid-session | "Sim closed." | [ ] | [ ] |
| 18 | Reconnect without restarting the app | Works as before | [ ] | [ ] |
| 19 | Wrong address; stopped host; different build | Clear error, buttons usable | [ ] | [ ] |
| 20 | Exit both | No FlightSync process left in Task Manager | [ ] | [ ] |
| 21 | 30 minute flight; note CPU and memory | Stable, log not flooded | [ ] | [ ] |

Repeat on MSFS 2024.

# Aircraft definitions

Profiles live in `definitions/FS2020/aircraft` and `definitions/FS2024/aircraft`, shared parts in `modules`. The format is YourControls' own and is unchanged.

## Layout
```yaml
include:
  - definitions/FS2020/modules/controls.yaml   # path from the program root
shared:
  - type: ToggleSwitch
    var_name: A:LIGHT TAXI
    var_units: Bool
    event_name: TOGGLE_TAXI_LIGHTS
master:
  - type: var
    var_name: A:PLANE ALTITUDE
    var_units: Feet
    var_type: f64
ignore:
  - L:SomeLocalOnlyVar
```
Sections: `shared`, `master`, `server`, `init` (see `AIRCRAFT_SYNC.md`), plus `include` and `ignore`. An unknown section name is an error.

`A:` marks a simulator variable (needs `var_units`), `L:` a local variable. `var_type` is `bool`, `i32` or `f64`.

## Entry types (case-insensitive)
| Type | Purpose |
|---|---|
| `var` | Copy the value |
| `event` | Forward a simulator event |
| `ToggleSwitch` | Fire a toggle (or on/off pair) when state differs |
| `NumSet` | Set a number through an event |
| `NumIncrement` | Step up or down to the value |
| `NumDigitSet` | Set digit by digit |
| `CustomCalculator` | Custom get and set calculator code |
| `ProgramAction`, `ProgramActionEvent` | Trigger an app action such as taking control |
| `LocalVarProxy`, `ResetWhenEquals`, `MultiplyDifferenceLocalVar` | Local variable helpers |

Common optional fields include `condition`, `use_calculator`, `event_param`, `interpolate`, `unreliable`, `update_every`, `cancel_h_events`. Not every type accepts every field; check the matching struct in `definitions.rs`. `NumIncrement` reads `conditions` (plural), unlike other types; no shipped profile uses it.

## Rules
- Exact duplicate `ToggleSwitch`, `NumIncrement` and `NumDigitSet` entries count once.
- Includes may nest 16 deep.
- A missing or unreadable include is logged and skipped; invalid YAML in one is an error.
- A variable used only in a `condition` is watched as `shared` unless declared elsewhere.
- `include` is ignored in definitions received from a host.

## Adding an aircraft
Copy the closest profile, include the modules it needs, add aircraft-specific entries, run `cargo test -p yourcontrols` (every shipped profile is loaded), then test in the simulator. Only use variables and events you have confirmed exist in that aircraft.

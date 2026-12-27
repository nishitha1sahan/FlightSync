//! Synchronization engine tests. No simulator is needed: none of these write to SimConnect.

use std::{path::PathBuf, sync::Once, thread::sleep, time::Duration};

use super::*;

// Definition files include each other by paths relative to the repository root
fn repository_root() -> PathBuf {
    let root = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."));
    static ENTER: Once = Once::new();
    ENTER.call_once(|| std::env::set_current_dir(&root).unwrap());
    root
}

fn load(yaml: &str) -> Result<Definitions, Error> {
    let mut definitions = Definitions::new();
    definitions.parse_yaml(serde_yaml::from_str(yaml).unwrap())?;
    Ok(definitions)
}

fn permission(is_master: bool) -> SyncPermission {
    SyncPermission {
        is_server: false,
        is_master,
        is_init: false,
    }
}

fn local_change(definitions: &mut Definitions, var_name: &str, value: f64) {
    definitions.process_local_var(GetResult {
        var_name: var_name.to_string(),
        value,
    });
}

const COCKPIT: &str = "
shared:
  - { type: var, var_name: 'L:SWITCH' }
master:
  - { type: var, var_name: 'L:THROTTLE', unreliable: true }
";

#[test]
fn every_shipped_profile_loads_and_survives_the_network() {
    let root = repository_root();

    for sim in ["FS2020", "FS2024"] {
        let folder = root.join("definitions").join(sim).join("aircraft");
        let mut count = 0;

        for file in std::fs::read_dir(folder).unwrap() {
            let path = file.unwrap().path();
            let mut host = Definitions::new();
            host.load_config(path.to_str().unwrap().to_string())
                .unwrap_or_else(|e| panic!("{:?}: {}", path, e));

            let mut joiner = Definitions::new();
            joiner
                .load_config_from_bytes(host.get_buffer_bytes().into_boxed_slice())
                .unwrap_or_else(|e| panic!("{:?}: {}", path, e));

            assert_eq!(
                host.get_number_avars(),
                joiner.get_number_avars(),
                "{:?}",
                path
            );
            assert_eq!(
                host.get_number_lvars(),
                joiner.get_number_lvars(),
                "{:?}",
                path
            );
            assert_eq!(
                host.get_number_events(),
                joiner.get_number_events(),
                "{:?}",
                path
            );
            count += 1;
        }

        assert!(count > 0);
    }
}

#[test]
fn only_the_control_holder_sends_flight_controls() {
    let mut definitions = load(COCKPIT).unwrap();
    local_change(&mut definitions, "L:SWITCH", 1.0);
    local_change(&mut definitions, "L:THROTTLE", 0.5);

    let (unreliable, reliable) = definitions.get_sync(&permission(false));
    assert!(unreliable.is_none());
    assert!(reliable.unwrap().lvars.contains_key("L:SWITCH"));

    local_change(&mut definitions, "L:THROTTLE", 0.6);
    let (unreliable, reliable) = definitions.get_sync(&permission(true));
    assert!(unreliable.unwrap().lvars.contains_key("L:THROTTLE"));
    assert!(reliable.is_none());
}

#[test]
fn an_applied_value_is_not_sent_back() {
    let mut definitions = load(COCKPIT).unwrap();
    definitions
        .last_written
        .record("L:SWITCH", &VarReaderTypes::F64(1.0));

    local_change(&mut definitions, "L:SWITCH", 1.0);

    let (unreliable, reliable) = definitions.get_sync(&permission(true));
    assert!(unreliable.is_none() && reliable.is_none());
}

#[test]
fn a_late_joiner_snapshot_holds_current_state_except_ignored() {
    let mut definitions = load(
        "
shared:
  - { type: var, var_name: 'L:SWITCH' }
  - { type: var, var_name: 'L:PRIVATE' }
ignore:
  - 'L:PRIVATE'
",
    )
    .unwrap();

    for name in ["L:SWITCH", "L:PRIVATE"] {
        definitions.lvarstransfer.set_current_for_test(name, 1.0);
    }

    let snapshot = definitions.get_all_current();
    assert!(snapshot.lvars.contains_key("L:SWITCH"));
    assert!(!snapshot.lvars.contains_key("L:PRIVATE"));
}

#[test]
fn a_throttled_value_is_sent_once_its_period_passes() {
    let mut definitions = load(
        "
shared:
  - { type: var, var_name: 'L:GAUGE', update_every: 0.05 }
",
    )
    .unwrap();
    let period = definitions.periods.get_mut("L:GAUGE").unwrap();
    let first = period.offer(VarReaderTypes::F64(1.0));
    assert!(first.is_some());
    assert!(period.offer(VarReaderTypes::F64(2.0)).is_none());

    definitions.flush_pending();
    assert!(definitions.current_sync.is_empty());

    sleep(Duration::from_millis(60));
    definitions.flush_pending();
    assert_eq!(
        definitions.current_sync.lvars["L:GAUGE"],
        VarReaderTypes::F64(2.0)
    );
}

#[test]
fn a_condition_does_not_change_who_may_send_a_variable() {
    let definitions = load(
        "
master:
  - { type: var, var_name: 'L:THROTTLE' }
shared:
  - type: var
    var_name: 'L:SWITCH'
    condition:
      var: { var_name: 'L:THROTTLE', var_type: f64 }
      greater_than: { F64: 0 }
",
    )
    .unwrap();

    assert!(!definitions.can_sync("L:THROTTLE", &permission(false)));
}

#[test]
fn a_repeated_toggle_is_only_registered_once() {
    let toggle = "{ type: ToggleSwitch, var_name: 'L:A', event_name: TOGGLE_A }";
    let definitions = load(&format!("shared:\n  - {}\n  - {}\n", toggle, toggle)).unwrap();

    assert_eq!(definitions.mappings["L:A"].len(), 1);
}

#[test]
fn invalid_definitions_are_errors_not_crashes() {
    assert!(load("shared:\n  - { type: nonsense }\n").is_err());
    assert!(load("shared:\n  - { var_name: 'L:A' }\n").is_err());
    assert!(load("nonsense:\n  - { type: var, var_name: 'L:A' }\n").is_err());
    assert!(load("include:\n  - [1]\n").is_err());
    assert!(load("ignore:\n  - [1]\n").is_err());
    assert!(load("shared:\n  - { type: var, var_name: 'A' }\n").is_err());
}

#[test]
fn files_that_include_each_other_are_refused() {
    let path = std::env::temp_dir().join(format!("yc_loop_{}.yaml", std::process::id()));
    let name = path.to_str().unwrap().replace('\\', "/");
    std::fs::write(&path, format!("include:\n  - '{}'\n", name)).unwrap();

    let mut definitions = Definitions::new();
    // The innermost file is skipped, so loading ends instead of recursing forever
    assert!(definitions.load_config(name).is_ok());
    std::fs::remove_file(path).ok();
}

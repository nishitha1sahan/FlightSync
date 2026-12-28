use log::{info, warn};
use serde_json::{json, Value};
use simconnect::{DispatchResult, SimConnector};

use crate::definitions::Definitions;

// Kept clear of the client event ids that definitions map from 0 upwards
const AIRCRAFT_LOADED_EVENT: u32 = 0x00FF_0001;
const AIRCRAFT_LOADED_REQUEST: u32 = 0x00FF_0002;

/// What the simulator has told us about itself
#[derive(Default)]
pub struct SimInfo {
    pub connected: bool,
    pub simulator: String,
    pub aircraft: String,
}

impl SimInfo {
    pub fn to_json(&self) -> Value {
        json!({
            "connected": self.connected,
            "simulator": self.simulator,
            "aircraft": self.aircraft,
        })
    }
}

pub struct SimState {
    pub(crate) info: SimInfo,
    pub(crate) conn: SimConnector,
    pub(crate) definitions: Definitions,
}

impl SimState {
    pub fn new() -> Self {
        Self {
            info: SimInfo::default(),
            conn: SimConnector::new(),
            definitions: Definitions::new(),
        }
    }

    /// Forgets the old connection, which also closes it
    pub fn reset_connection(&mut self) {
        self.conn = SimConnector::new();
        self.info = SimInfo::default();
    }

    /// Asks for the loaded aircraft now and whenever it changes
    pub fn watch_aircraft(&mut self) {
        self.info.connected = true;
        self.conn
            .subscribe_to_system_event(AIRCRAFT_LOADED_EVENT, "AircraftLoaded");
        self.conn
            .request_system_state(AIRCRAFT_LOADED_REQUEST, "AircraftLoaded");
    }

    pub fn has_control(&self) -> bool {
        self.definitions.has_control()
    }

    pub fn take_control(&mut self) {
        self.definitions.on_control_change(&self.conn, true);
    }
    pub fn lose_control(&mut self) {
        self.definitions.on_control_change(&self.conn, false);
    }
}

pub enum SimAction {
    StopTransfer(String),
    Opened(String),
    AircraftLoaded(String),
}

fn c_string(chars: &[std::os::raw::c_char]) -> String {
    let bytes: Vec<u8> = chars
        .iter()
        .map(|&x| x as u8)
        .take_while(|&x| x != 0)
        .collect();
    String::from_utf8_lossy(&bytes).into_owned()
}

/// The simulator reports the path of aircraft.cfg. Its folder names the aircraft.
pub fn aircraft_name_from_path(path: &str) -> String {
    let parts: Vec<&str> = path.split(['\\', '/']).filter(|x| !x.is_empty()).collect();
    match parts.as_slice() {
        [.., folder, file] if file.to_ascii_lowercase().ends_with(".cfg") => folder.to_string(),
        [.., last] => last.to_string(),
        [] => String::new(),
    }
}

pub struct SimController;

impl SimController {
    pub fn poll(state: &mut SimState) -> Option<SimAction> {
        while let Ok(message) = state.conn.get_next_message() {
            if let Some(action) =
                SimHandler::handle_message(&state.conn, &mut state.definitions, message)
            {
                return Some(action);
            }
        }

        None
    }
}

pub struct SimHandler;

impl SimHandler {
    fn handle_message(
        conn: &SimConnector,
        definitions: &mut Definitions,
        message: DispatchResult,
    ) -> Option<SimAction> {
        match message {
            DispatchResult::SimObjectData(data) => {
                definitions.process_sim_object_data(conn, data);
                None
            }
            DispatchResult::Exception(data) => {
                let exception = unsafe { std::ptr::addr_of!(data.dwException).read_unaligned() };
                warn!("[SIM] SimConnect exception occurred: {}", exception);

                if exception == 31 {
                    return Some(SimAction::StopTransfer(
                        "Could not connect to the YourControls gauge. Do you have the community package installed correctly?"
                            .to_string(),
                    ));
                }

                None
            }
            DispatchResult::ClientData(data) => {
                definitions.process_client_data(data);
                None
            }
            DispatchResult::Event(data) => {
                definitions.process_event_data(data);
                None
            }
            DispatchResult::Open(data) => {
                let name = unsafe { std::ptr::addr_of!(data.szApplicationName).read_unaligned() };
                let major =
                    unsafe { std::ptr::addr_of!(data.dwApplicationVersionMajor).read_unaligned() };
                let minor =
                    unsafe { std::ptr::addr_of!(data.dwApplicationVersionMinor).read_unaligned() };
                let simulator = format!("{} {}.{}", c_string(&name), major, minor);
                info!("[SIM] Simulator reports {}", simulator);
                Some(SimAction::Opened(simulator))
            }
            DispatchResult::EventFilename(data) => {
                let id = unsafe { std::ptr::addr_of!(data._base.uEventID).read_unaligned() };
                if id != AIRCRAFT_LOADED_EVENT {
                    return None;
                }
                let path = unsafe { std::ptr::addr_of!(data.szFileName).read_unaligned() };
                Some(SimAction::AircraftLoaded(aircraft_name_from_path(
                    &c_string(&path),
                )))
            }
            DispatchResult::SystemState(data) => {
                let id = unsafe { std::ptr::addr_of!(data.dwRequestID).read_unaligned() };
                if id != AIRCRAFT_LOADED_REQUEST {
                    return None;
                }
                let path = unsafe { std::ptr::addr_of!(data.szString).read_unaligned() };
                Some(SimAction::AircraftLoaded(aircraft_name_from_path(
                    &c_string(&path),
                )))
            }
            DispatchResult::Quit(_) => Some(SimAction::StopTransfer("Sim closed.".to_string())),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aircraft_is_named_after_its_folder() {
        assert_eq!(
            aircraft_name_from_path("SimObjects\\Airplanes\\Asobo_C172sp\\aircraft.CFG"),
            "Asobo_C172sp"
        );
        assert_eq!(aircraft_name_from_path("plane.air"), "plane.air");
        assert_eq!(aircraft_name_from_path(""), "");
    }
}

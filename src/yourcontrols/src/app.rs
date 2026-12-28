use crate::simconfig;

use crossbeam_channel::{unbounded, Receiver, TryRecvError};
use laminar::Metrics;
use log::error;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::{
    net::IpAddr,
    sync::{
        atomic::{AtomicBool, Ordering::SeqCst},
        Arc, Mutex,
    },
    thread,
};

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub enum ConnectionMethod {
    Direct,
    Relay,
    CloudServer,
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum AppMessage {
    StartServer {
        username: String,
        is_ipv6: bool,
        use_upnp: bool,
        port: u16,
        method: ConnectionMethod,
    },
    Connect {
        username: String,
        session_id: Option<String>,
        isipv6: bool,
        ip: Option<IpAddr>,
        hostname: Option<String>,
        port: Option<u16>,
        method: ConnectionMethod,
    },
    TransferControl {
        target: String,
    },
    SetObserver {
        target: String,
        is_observer: bool,
    },
    LoadAircraft {
        config_file_name: String,
        sim: String,
    },
    Disconnect,
    Startup,
    ForceTakeControl,
    UpdateConfig {
        new_config: simconfig::Config,
    },
    GoObserver,
    RestoreDefaults,
    EmulatorRequestVars,
    EmulatorAddVar {
        name: String,
    },
    EmulatorRemoveVar {
        name: String,
    },
    EmulatorSetVar {
        name: String,
        value: f64,
    },
}

fn get_message_str(type_string: &str, data: &str) -> String {
    format!(
        r#"MessageReceived({})"#,
        serde_json::json!({"type": type_string, "data": data})
    )
}

fn build_page() -> String {
    format!(
        r##"<!DOCTYPE html>
<html>
<head>
    <meta http-equiv="X-UA-Compatible" content="IE=edge">
    <meta charset="utf-8">
    <style>{css}</style>
</head>
<body>
    {body}
    {emulator_body}
    <script>{js_emulator}</script>
    <script>{js}</script>
</body>
</html>
"##,
        css = include_str!("../web/stylesheet.css"),
        body = include_str!("../web/index.html"),
        emulator_body = include_str!("../web/emulator.html"),
        js = include_str!("../web/main.js"),
        js_emulator = include_str!("../web/emulator.js")
    )
}

pub struct App {
    app_handle: Arc<Mutex<Option<web_view::Handle<i32>>>>,
    exited: Arc<AtomicBool>,
    rx: Receiver<AppMessage>,
}

impl App {
    pub fn setup(title: String) -> Self {
        let (tx, rx) = unbounded();

        let handle = Arc::new(Mutex::new(None));
        let handle_clone = handle.clone();
        let exited = Arc::new(AtomicBool::new(false));
        let exited_clone = exited.clone();

        thread::spawn(move || {
            let page = build_page();

            let webview = web_view::builder()
                .title(&title)
                .content(web_view::Content::Html(page))
                .invoke_handler(move |_, arg| {
                    match serde_json::from_str(arg) {
                        Ok(message) => {
                            tx.try_send(message).ok();
                        }
                        Err(e) => error!("[UI] Ignored a message from the window: {}", e),
                    }

                    Ok(())
                })
                .user_data(0)
                .resizable(true)
                .size(1040, 860)
                .build();

            match webview {
                Ok(webview) => {
                    if let Ok(mut handle) = handle_clone.lock() {
                        *handle = Some(webview.handle());
                    }
                    webview.run().ok();
                }
                Err(e) => error!("[UI] Could not open the window: {:?}", e),
            }

            // Also ends the program when there is no window, so no process is left behind
            exited_clone.store(true, SeqCst);
        });

        // Run
        Self {
            app_handle: handle,
            exited,
            rx,
        }
    }

    pub fn exited(&self) -> bool {
        self.exited.load(SeqCst)
    }

    pub fn get_next_message(&self) -> Result<AppMessage, TryRecvError> {
        self.rx.try_recv()
    }

    pub fn invoke(&self, type_string: &str, data: Option<&str>) {
        let handle = self.app_handle.lock().unwrap();
        if handle.is_none() {
            return;
        }
        // Send data to javascript
        let data = data.unwrap_or_default().to_string();
        let type_string = type_string.to_owned();
        handle
            .as_ref()
            .unwrap()
            .dispatch(move |webview| {
                webview
                    .eval(get_message_str(type_string.as_str(), data.as_str()).as_str())
                    .ok();
                Ok(())
            })
            .ok();
    }

    pub fn error(&self, msg: &str) {
        self.invoke("error", Some(msg));
    }

    pub fn attempt(&self) {
        self.invoke("attempt", None);
    }

    pub fn connected(&self) {
        self.invoke("connected", None);
    }

    pub fn server_fail(&self, reason: &str) {
        self.invoke("server_fail", Some(reason));
    }

    pub fn client_fail(&self, reason: &str) {
        self.invoke("client_fail", Some(reason));
    }

    pub fn gain_control(&self) {
        self.invoke("control", None);
    }

    pub fn lose_control(&self) {
        self.invoke("lostcontrol", None);
    }

    pub fn server_started(&self) {
        self.invoke("server", None);
    }

    pub fn set_session_code(&self, code: &str) {
        self.invoke("session", Some(code));
    }

    pub fn new_connection(&self, name: &str) {
        self.invoke("newconnection", Some(name));
    }

    pub fn lost_connection(&self, name: &str) {
        self.invoke("lostconnection", Some(name));
    }

    pub fn observing(&self, observing: bool) {
        if observing {
            self.invoke("observing", None);
        } else {
            self.invoke("stop_observing", None);
        }
    }

    pub fn set_observing(&self, name: &str, observing: bool) {
        if observing {
            self.invoke("set_observing", Some(name));
        } else {
            self.invoke("set_not_observing", Some(name));
        }
    }

    pub fn set_incontrol(&self, name: &str) {
        self.invoke("set_incontrol", Some(name));
    }

    pub fn add_fs2020_aircraft(&self, name: &str) {
        self.invoke("add_fs2020_aircraft", Some(name));
    }

    pub fn add_fs2024_aircraft(&self, name: &str) {
        self.invoke("add_fs2024_aircraft", Some(name));
    }

    pub fn set_aircraft(&self, config: &str) {
        self.invoke("set_aircraft", Some(config));
    }

    /// Synchronization has started in both directions
    pub fn active(&self) {
        self.invoke("active", None);
    }

    pub fn warning(&self, msg: &str) {
        self.invoke("warning", Some(msg));
    }

    pub fn sim_status(&self, status: &serde_json::Value) {
        self.invoke("sim_status", Some(&status.to_string()));
    }

    pub fn definition_loaded(&self, name: &str) {
        self.invoke("definition", Some(name));
    }

    pub fn send_about(&self, about: &serde_json::Value) {
        self.invoke("about", Some(&about.to_string()));
    }

    pub fn send_compatibility(&self, value: &str) {
        self.invoke("compatibility", Some(value));
    }

    pub fn send_config(&self, value: &str) {
        self.invoke("config_msg", Some(value));
    }

    pub fn send_network(&self, metrics: &Metrics) {
        self.invoke(
            "metrics",
            Some(
                json!({
                    "sentPackets": metrics.sent_packets,
                    "receivePackets": metrics.received_packets,
                    "sentBandwidth": metrics.sent_kbps,
                    "receiveBandwidth": metrics.receive_kbps,
                    "packetLoss": metrics.packet_loss,
                    "ping": metrics.rtt/2.0
                })
                .to_string()
                .as_str(),
            ),
        )
    }

    pub fn set_host(&self) {
        self.invoke("host", None);
    }

    pub fn emulator_enabled(&self, enabled: bool) {
        self.invoke(
            "emulator_enabled",
            Some(if enabled { "true" } else { "false" }),
        );
    }

    pub fn send_emulator_vars(&self, value: &str) {
        self.invoke("emulator_vars", Some(value));
    }

    pub fn send_emulator_var_value(&self, value: &str) {
        self.invoke("emulator_value", Some(value));
    }

    pub fn emulator_error(&self, reason: &str) {
        self.invoke("emulator_error", Some(reason));
    }
}

//! Checks on what the user typed, before it reaches networking.

use std::net::IpAddr;
use yourcontrols_net::is_valid_name;

use crate::app::ConnectionMethod;

pub fn username(name: &str) -> Result<(), &'static str> {
    if is_valid_name(name) {
        Ok(())
    } else {
        Err("Enter a pilot name of 1 to 64 characters.")
    }
}

pub fn port(port: u16) -> Result<(), &'static str> {
    if port == 0 {
        Err("Enter a port number from 1 to 65535.")
    } else {
        Ok(())
    }
}

pub fn join(
    method: &ConnectionMethod,
    session_id: Option<&str>,
    ip: Option<IpAddr>,
    hostname: Option<&str>,
    target_port: Option<u16>,
    cloud_available: bool,
) -> Result<(), &'static str> {
    match method {
        ConnectionMethod::Direct => {
            if ip.is_none() && hostname.map_or(true, |x| x.trim().is_empty()) {
                return Err("Enter the host's IP address or hostname.");
            }
            port(target_port.unwrap_or(0))
        }
        ConnectionMethod::CloudServer if !cloud_available => {
            Err("This build has no cloud server configured. Use a direct connection.")
        }
        ConnectionMethod::CloudServer => {
            if session_id.map_or(true, |x| x.trim().is_empty()) {
                Err("Enter the session code.")
            } else {
                Ok(())
            }
        }
        ConnectionMethod::Relay => Err("Join a Cloud Host session with Cloud Server."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn join_form_is_checked() {
        let direct = ConnectionMethod::Direct;
        let cloud = ConnectionMethod::CloudServer;
        let ip = Some("192.168.1.2".parse().unwrap());

        assert!(join(&direct, None, ip, None, Some(25071), false).is_ok());
        assert!(join(&direct, None, None, Some("my.host"), Some(1), false).is_ok());
        assert!(join(&direct, None, None, None, Some(25071), false).is_err());
        assert!(join(&direct, None, ip, None, None, false).is_err());
        assert!(join(&cloud, Some("ABCD"), None, None, None, true).is_ok());
        assert!(join(&cloud, Some("ABCD"), None, None, None, false).is_err());
        assert!(join(&cloud, None, None, None, None, true).is_err());
    }

    #[test]
    fn names_and_ports_are_checked() {
        assert!(username("Pilot One").is_ok());
        assert!(username("").is_err());
        assert!(username(&"a".repeat(65)).is_err());
        assert!(port(0).is_err());
    }
}

//! FlightSync does not update itself. The original YourControls updater downloaded and ran the
//! upstream installer, which would have replaced this program with the original one.

use semver::Version;

pub struct Updater;

impl Updater {
    pub fn new() -> Self {
        Self
    }

    pub fn get_version(&self) -> Version {
        Version::parse(env!("CARGO_PKG_VERSION")).unwrap()
    }

    pub fn get_version_string(&self) -> String {
        self.get_version().to_string()
    }
}

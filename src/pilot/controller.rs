// SPDX-License-Identifier: GPL-3.0-only

use serde::{Deserialize, Serialize};

use super::protocol::Actual;

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub enum Login {
    #[default]
    Off,
    Legacy,
    Pilot,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Preferences {
    pub keepalive: bool,
    pub login: Login,
}

impl Preferences {
    pub fn set_login(&mut self, enabled: bool) -> bool {
        let enabled_keepalive = enabled && self.login == Login::Off && !self.keepalive;
        if enabled {
            self.login = Login::Pilot;
            self.keepalive |= enabled_keepalive;
        } else {
            self.login = Login::Off;
        }
        enabled_keepalive
    }

    pub fn starts_at_login(self, source: Login) -> bool {
        self.login != Login::Off && self.login == source
    }

    pub fn attach(self, actual: Actual) -> bool {
        self.keepalive && actual == Actual::Running
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_four_preferences_are_independent_after_enabling_login() {
        for (login, keepalive) in [(false, false), (true, false), (false, true), (true, true)] {
            let mut prefs = Preferences::default();
            assert_eq!(prefs.set_login(login), login);
            prefs.keepalive = keepalive;
            assert_eq!(prefs.starts_at_login(Login::Pilot), login);
            assert!(!prefs.starts_at_login(Login::Legacy));
            assert!(!prefs.attach(Actual::Stopped));
            assert!(prefs.attach(Actual::Running) == keepalive);
            assert!(!prefs.set_login(login));
            assert_eq!(prefs.keepalive, keepalive);
        }
    }
}

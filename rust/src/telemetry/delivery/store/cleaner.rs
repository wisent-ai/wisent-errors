//! What is cleaned out of every text before it leaves this machine: the
//! user's home directory and this machine's host name.

use super::host_name;

/// What is taken out of every text before it is queued: the user's home
/// directory, and this machine's host name (with and without its domain).
pub(crate) struct Cleaner {
    home: Option<String>,
    hosts: Vec<String>,
}

impl Cleaner {
    pub(crate) fn of_this_machine() -> Self {
        let home = std::env::var("HOME")
            .ok()
            .map(|home| home.trim_end_matches('/').to_owned())
            .filter(|home| home.len() > 1);
        let mut hosts = Vec::new();
        if let Some(host) = host_name().filter(|host| host != "localhost") {
            if let Some((short, _)) = host.split_once('.') {
                if !short.is_empty() {
                    hosts.push(short.to_owned());
                }
            }
            hosts.insert(0, host);
        }
        Self { home, hosts }
    }

    pub(crate) fn clean(&self, text: &str) -> String {
        let mut cleaned = match &self.home {
            Some(home) => text.replace(home.as_str(), "~"),
            None => text.to_owned(),
        };
        for host in &self.hosts {
            cleaned = cleaned.replace(host.as_str(), "<this-host>");
        }
        cleaned
    }
}

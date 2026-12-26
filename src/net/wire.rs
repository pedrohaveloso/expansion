//! Messages between the host and its guests. Bump `PROTOCOL` whenever any of them changes,
//! and also when the ships or the rules do: both sides build the battle on their own.

use crate::campaign::Campaign;
use crate::sim::ai::Order;
use crate::sim::field::Rock;
use crate::sim::replica::{Console, Newcomer, News, Report};
use crate::sim::spec::ShipClass;
use crate::sim::stores::Loadout;
use crate::sim::{ShipId, Verdict};
use crate::view::game::{Mode, Setup};
use serde::{Deserialize, Serialize, de::DeserializeOwned};

pub const PROTOCOL: u32 = 3;
/// People in one battle, the host included.
pub const MAX_PLAYERS: usize = 4;
/// Longest name shown on the field.
const NAME_LENGTH: usize = 16;

/// From a guest, in order and guaranteed.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ToHost {
    /// Always first. Its shape must never change, so versions can tell each other apart.
    Hello { protocol: u32, name: String },
    Choice {
        class: ShipClass,
        side: u8,
        loadout: Loadout,
    },
    /// The hulls of this battle are ready to be drawn.
    Ready { battle: u32 },
    /// Instruction to the automatic captains of the same side.
    Order(Order),
    /// Back to the lobby; the ship goes to an automatic captain.
    Leave { battle: u32 },
}

/// The controls of a guest at one step. Sent once and never repeated: a newer one follows.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Input {
    pub battle: u32,
    pub tick: u64,
    pub console: Console,
}

/// From the host, in order and guaranteed.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ToGuest {
    /// Same warning as `ToHost::Hello`.
    WrongVersion {
        protocol: u32,
    },
    Lobby(Box<Lobby>),
    Start(Box<Start>),
    Dispatch {
        battle: u32,
        tick: u64,
        news: Vec<News>,
    },
    Over {
        battle: u32,
        verdict: Verdict,
    },
    /// The host went back to the menu.
    Closed {
        battle: u32,
    },
}

/// Frequent and disposable: only the newest one matters.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Bulletin {
    pub battle: u32,
    /// Steps by which this guest's controls arrive before they are due.
    pub margin: i32,
    pub report: Report,
}

/// Who is here and what the host is preparing.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Lobby {
    /// The host first.
    pub players: Vec<Player>,
    /// Index of whoever receives this.
    pub you: usize,
    pub mode: Option<Mode>,
    pub setup: Setup,
    /// Ships of the campaign squadron, the flagship first; empty outside a campaign.
    pub squadron: Vec<(String, ShipClass)>,
    pub fighting: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Player {
    pub name: String,
    pub class: ShipClass,
    pub side: u8,
}

/// Recipe for a battle, plus what has happened since when joining one under way.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Start {
    pub battle: u32,
    pub mode: Mode,
    pub setup: Setup,
    pub seed: u64,
    pub campaign: Option<Campaign>,
    /// Sent as they are: rounding may differ between systems, and rocks are never corrected.
    pub rocks: Vec<Rock>,
    /// Ship of whoever receives this.
    pub ship: ShipId,
    pub joined: Vec<Newcomer>,
    pub wave: u32,
    pub now: Report,
}

/// `None` only if the value cannot be represented, which none of ours can.
pub fn encode<T: Serialize>(message: &T) -> Option<Vec<u8>> {
    postcard::to_allocvec(message).ok()
}

pub fn decode<T: DeserializeOwned>(bytes: &[u8]) -> Option<T> {
    postcard::from_bytes(bytes).ok()
}

/// Name fit to be shown: printable, short and never empty.
pub fn clean_name(name: &str) -> String {
    let clean: String = name
        .chars()
        .filter(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_' | '.'))
        .take(NAME_LENGTH)
        .collect();
    match clean.trim() {
        "" => "Comandante".into(),
        name => name.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_trimmed_to_something_printable() {
        assert_eq!(clean_name("  Zoé\n\u{202e}!! "), "Zoé");
        assert_eq!(clean_name("\t"), "Comandante");
        assert_eq!(clean_name(&"a".repeat(80)).len(), NAME_LENGTH);
    }

    #[test]
    fn noise_is_refused() {
        let noise = [0xffu8; 64];
        assert!(decode::<Input>(&noise).is_none());
        assert!(decode::<ToGuest>(&noise).is_none());
        assert!(decode::<ToHost>(&[]).is_none());
    }
}

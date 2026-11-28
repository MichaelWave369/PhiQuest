//! Deterministic adventure state. Narrators must not mutate this state directly.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Room { Deck, Engineering, Bridge, Cargo }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome { Playing, Dead, Won }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Game {
    room: Room,
    wrench: bool,
    fuse: bool,
    powered: bool,
    outcome: Outcome,
}
impl Default for Game {
    fn default() -> Self {
        Self { room: Room::Deck, wrench: false, fuse: false, powered: false, outcome: Outcome::Playing }
    }
}
impl Game {
    pub fn outcome(&self) -> Outcome { self.outcome }
    pub fn room(&self) -> Room { self.room }
    pub fn score(&self) -> u16 {
        u16::from(self.wrench) * 30 + u16::from(self.fuse) * 60
            + u16::from(self.powered) * 90 + u16::from(self.outcome == Outcome::Won) * 189
    }
    pub fn inventory(&self) -> String {
        let mut items = Vec::new();
        if self.wrench { items.push("wrench"); }
        if self.fuse && !self.powered { items.push("fuse"); }
        if items.is_empty() { "Empty".into() } else { items.join(", ") }
    }
    pub fn look(&self) -> &'static str {
        match self.room {
            Room::Deck => "Waste Disposal Deck 369. A wrench lies beside the recycling chute. Exits: engineering, bridge, cargo.",
            Room::Engineering => "The reactor is offline. Its service panel needs a wrench and a replacement fuse. Exit: deck.",
            Room::Bridge => "A launch console blinks. A sign reads: DO NOT LAUNCH WITHOUT POWER. Exit: deck.",
            Room::Cargo => "A replacement fuse sits on a crate. An airlock bears a very large warning label. Exit: deck.",
        }
    }
    pub fn act(&mut self, input: &str) -> String {
        let command = input.split_whitespace().collect::<Vec<_>>().join(" ").to_ascii_lowercase();
        match command.as_str() {
            "restart" => { *self = Self::default(); return self.look().into(); }
            "help" => return "look | go <room> | take <item> | repair | launch | open airlock | inventory | score | restart | quit".into(),
            "inventory" | "i" => return self.inventory(),
            "score" => return format!("{} / 369", self.score()),
            _ => {}
        }
        if self.outcome != Outcome::Playing {
            return "This run is over. Type restart to begin again.".into();
        }
        if let Some(dest) = command.strip_prefix("go ") {
            let next = match (self.room, dest) {
                (Room::Deck, "engineering") => Some(Room::Engineering),
                (Room::Deck, "bridge") => Some(Room::Bridge),
                (Room::Deck, "cargo") => Some(Room::Cargo),
                (Room::Engineering | Room::Bridge | Room::Cargo, "deck") => Some(Room::Deck),
                _ => None,
            };
            return if let Some(room) = next { self.room = room; self.look().into() }
                else { "No such exit from here.".into() };
        }
        match command.as_str() {
            "look" | "l" => self.look().into(),
            "take wrench" if self.room == Room::Deck && !self.wrench => {
                self.wrench = true; "Wrench acquired. Management calls this a promotion.".into()
            }
            "take fuse" if self.room == Room::Cargo && !self.fuse => {
                self.fuse = true; "Fuse acquired.".into()
            }
            "take wrench" | "take fuse" => "That item is not available here.".into(),
            "repair" if self.room == Room::Engineering && self.powered => "The reactor is already running.".into(),
            "repair" if self.room == Room::Engineering && self.wrench && self.fuse => {
                self.powered = true; "Reactor online. The lights flicker with almost convincing competence.".into()
            }
            "repair" if self.room == Room::Engineering => "You need a wrench and a fuse.".into(),
            "launch" if self.room == Room::Bridge && self.powered => {
                self.outcome = Outcome::Won; "Launch successful! You have escaped Deck 369. Score: 369 / 369.".into()
            }
            "launch" if self.room == Room::Bridge => "Launch refused: reactor offline.".into(),
            "open airlock" if self.room == Room::Cargo => {
                self.outcome = Outcome::Dead; "You have been promoted to space debris. Type restart.".into()
            }
            _ => "Nothing happens. Type help for available commands.".into(),
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn complete_adventure() {
        let mut game = Game::default();
        for cmd in ["take wrench", "go cargo", "take fuse", "go deck", "go engineering", "repair", "go deck", "go bridge", "launch"] {
            game.act(cmd);
        }
        assert_eq!(game.outcome(), Outcome::Won);
        assert_eq!(game.score(), 369);
        assert_eq!(game.inventory(), "wrench");
    }
    #[test]
    fn illegal_actions_do_not_mutate_state() {
        let mut game = Game::default();
        let initial = game.clone();
        for cmd in ["take fuse", "go moon", "repair", "launch", "open airlock", "xyz"] { game.act(cmd); }
        assert_eq!(game, initial);
    }
    #[test]
    fn duplicate_pickups_do_not_inflate_score() {
        let mut game = Game::default();
        game.act("take wrench"); game.act("take wrench");
        assert_eq!(game.score(), 30);
    }
    #[test]
    fn repair_and_launch_require_prerequisites() {
        let mut game = Game::default();
        game.act("go engineering"); game.act("repair");
        assert!(!game.powered);
        game.act("go deck"); game.act("go bridge"); game.act("launch");
        assert_eq!(game.outcome(), Outcome::Playing);
        assert_eq!(game.score(), 0);
    }
    #[test]
    fn death_is_terminal_and_restart_is_clean() {
        let mut game = Game::default();
        game.act("take wrench"); game.act("go cargo"); game.act("open airlock");
        assert_eq!(game.outcome(), Outcome::Dead);
        let dead = game.clone();
        game.act("take fuse"); game.act("go deck");
        assert_eq!(game, dead);
        game.act("restart");
        assert_eq!(game, Game::default());
    }
}

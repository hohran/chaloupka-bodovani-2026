use crate::{character::Character, journal::Journal, shop::{DayGains, Inventory}};

static DAYS_TO_PLAY: u8 = 5;

pub struct Game {
    day: u8,
    groups: Vec<Inventory>,
    played: Vec<bool>,
    money_today: Vec<u32>,
    money_entered: bool,
    journal: Journal,
}

impl Game {
    pub fn new(groups: Vec<String>) -> Self {
        let n = groups.len();
        let journal = Journal::new(groups.clone());
        let groups = groups.iter().map(|g| Inventory::new(g.clone())).collect();
        Self {
            day: 0,
            groups,
            played: vec![false; n],
            money_today: vec![0; n],
            money_entered: false,
            journal,
        }
    }

    pub fn from_journal(journal: Journal) -> Self {
        let names = journal.group_names.clone();
        let n = names.len();
        let mut groups: Vec<Inventory> = names.iter().map(|g| Inventory::new(g.clone())).collect();
        let day = journal.days.len() as u8;
        // Replay the recorded history to reconstruct each group's state.
        for d in &journal.days {
            for i in 0..n {
                groups[i].get_money(d.money_from_games[i]);
                for c in &d.characters_bought[i] {
                    // Vojacky are not bought; end_day recreates them from zakladny.
                    if *c == Character::Vojacek {
                        continue;
                    }
                    groups[i].buy(*c);
                }
                groups[i].end_day();
            }
        }
        Self {
            day,
            groups,
            played: vec![false; n],
            money_today: vec![0; n],
            money_entered: false,
            journal,
        }
    }

    pub fn day(&self) -> u8 {
        self.day
    }

    pub fn group_count(&self) -> usize {
        self.groups.len()
    }

    pub fn group(&self, i: usize) -> &Inventory {
        &self.groups[i]
    }

    pub fn group_mut(&mut self, i: usize) -> &mut Inventory {
        &mut self.groups[i]
    }

    pub fn group_name(&self, i: usize) -> &str {
        self.groups[i].name()
    }

    pub fn has_played(&self, i: usize) -> bool {
        self.played[i]
    }

    pub fn any_played(&self) -> bool {
        self.played.iter().any(|&p| p)
    }

    pub fn all_played(&self) -> bool {
        self.played.iter().all(|&p| p)
    }

    pub fn money_entered(&self) -> bool {
        self.money_entered
    }

    pub fn is_finished(&self) -> bool {
        self.day > DAYS_TO_PLAY
    }

    /// Record the money each group earned from the games today and hand it to them.
    pub fn set_today_money(&mut self, amounts: Vec<u32>) {
        assert_eq!(amounts.len(), self.groups.len());
        for i in 0..self.groups.len() {
            self.groups[i].get_money(amounts[i]);
            self.money_today[i] = amounts[i];
        }
        self.money_entered = true;
    }

    pub fn mark_played(&mut self, i: usize) {
        self.played[i] = true;
    }

    /// Finish the current day: apply each group's end-of-day gains, record the
    /// day in the journal, and roll over to the next day. Returns the gains so
    /// the GUI can show a summary.
    pub fn advance_day(&mut self) -> Vec<DayGains> {
        let gains: Vec<DayGains> = (0..self.groups.len())
            .map(|i| self.groups[i].end_day())
            .collect();
        self.journal.new_day();
        self.journal.set_day_money(self.money_today.clone());
        self.journal
            .set_group_characters_for_today(self.groups.iter().map(|g| g.get_characters()).collect());
        self.day += 1;
        self.played = vec![false; self.groups.len()];
        self.money_today = vec![0; self.groups.len()];
        self.money_entered = false;
        gains
    }

    /// Final standings sorted from most points to least.
    pub fn final_standings(&self) -> Vec<(String, u32)> {
        let mut standings: Vec<(String, u32)> = self
            .groups
            .iter()
            .map(|g| (g.name().to_string(), g.get_final_points()))
            .collect();
        standings.sort_by(|a, b| b.1.cmp(&a.1));
        standings
    }

    pub fn encode_to_string(&self) -> String {
        self.journal.encode()
    }

    pub fn encode(&self, filepath: &str) -> std::io::Result<()> {
        std::fs::write(filepath, self.encode_to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::journal::Journal;

    const SAVE: &str = "prvni\ndruha\n\nDen 0\n10\n20\n\n\nDen 1\n20\n10\n0\n1\nDen 2\n0\n0\n\n\nDen 3\n100\n100\n20V\n5\n";

    #[test]
    fn loads_save_with_vojacek_without_panic() {
        let journal = Journal::decode(SAVE.to_string());
        assert_eq!(journal.group_names, vec!["prvni", "druha"]);
        assert_eq!(journal.days.len(), 4);
        let game = Game::from_journal(journal);
        assert_eq!(game.day(), 4);
        assert_eq!(game.group_count(), 2);
        // Final standings must be computable for every group.
        let standings = game.final_standings();
        assert_eq!(standings.len(), 2);
    }

    #[test]
    fn encode_decode_round_trip_is_stable() {
        let journal = Journal::decode(SAVE.to_string());
        let game = Game::from_journal(journal);
        let encoded = game.encode_to_string();
        // Re-decoding the freshly encoded journal yields the same day count.
        let again = Journal::decode(encoded);
        assert_eq!(again.days.len(), 4);
        assert_eq!(again.group_names, vec!["prvni", "druha"]);
    }
}

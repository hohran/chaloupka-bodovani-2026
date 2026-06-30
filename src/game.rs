use std::io::Write;

use crate::{journal::Journal, shop::Inventory, util::{read_char, read_num}};

static DAYS_TO_PLAY: u8 = 5;

pub struct Game {
    day: u8,
    groups: Vec<Inventory>,
    played: Vec<bool>,
    money_today: Vec<u32>,
    skipped_today: Option<usize>,
    journal: Journal,
}

impl Game {
    pub fn new(groups: Vec<String>) -> Self {
        let played = vec![false; groups.len()];
        let money_today = vec![0; groups.len()];
        let journal = Journal::new(groups.clone());
        let groups = groups.iter().map(|g| Inventory::new(g.clone())).collect();
        Self { day: 0, groups, played, money_today, skipped_today: None, journal }
    }

    pub fn from_journal(journal: Journal) -> Self {
        dbg!(&journal);
        let groups = journal.group_names.clone();
        let played = vec![false; groups.len()];
        let money_today = vec![0; groups.len()];
        let mut groups: Vec<Inventory> = groups.iter().map(|g| Inventory::new(g.clone())).collect();
        let day = journal.days.len() as u8;
        for day in &journal.days {
            for i in 0..groups.len() {
                groups[i].get_money(day.money_from_games[i]);
                for c in &day.characters_bought[i] {
                    groups[i].buy_character(c.key());
                }
                groups[i].end_day();
            }
        }
        Self { day, groups, played, money_today, skipped_today: None, journal }
    }

    // gets the index of the next group to play (decided by their money got for today)
    pub fn get_next_group(&mut self) -> Option<usize> {
        let mut max = None;
        for i in 0..self.groups.len() {
            if self.played[i] { continue; }
            if self.skipped_today == Some(i) {
                self.skipped_today = None;
                continue;
            }
            if max.is_none() {
                max = Some(i);
            } else if let Some(max_idx) = max {
                if self.money_today[max_idx] < self.money_today[i] {
                    max = Some(i);
                }
            }
        }
        max
    }

    pub fn get_money(&mut self) -> bool {
        if read_char("'Enter' pro zadani penez, 'x' pro ukonceni") == Some('x') {
            return false;
        }
        for i in 0..self.groups.len() {
            let m = self.get_today_money(i);
            self.groups[i].get_money(m);
            self.money_today[i] = m;
        }
        true
    }

    fn get_today_money(&self, i: usize) -> u32 {
        read_num(self.groups[i].name()).unwrap_or_else(|| self.get_today_money(i) as usize) as u32
    }

    pub fn end(&self) {
        let mut groups = self.groups.clone();
        groups.sort_by(|a, b| a.get_final_points().cmp(&b.get_final_points()));
        println!("Vyhodnoceni:");
        for i in 0..groups.len() {
            let g = &groups[i];
            println!("{i}: {} s {} body", g.name(), g.get_final_points())
        }
    }

    pub fn encode(&self, filepath: &str) {
        std::fs::write(filepath, &self.journal.encode()).unwrap();
    }

    fn start_new_day(&mut self) -> bool {
        self.played = vec![false; self.groups.len()];
        self.get_money()
    }

    fn end_day(&mut self) {
        self.day += 1;
        self.journal.new_day();
        self.journal.set_day_money(self.money_today.clone());
        self.journal.set_group_characters_for_today(self.groups.iter().map(|g| g.get_characters()).collect());
    }

    pub fn play(&mut self) {
        if self.day > DAYS_TO_PLAY {
            self.end();
            return;
        }
        if !self.start_new_day() {
            return
        }
        loop {
            let Some(group_idx) = self.get_next_group() else {
                self.end_day();
                if self.day > DAYS_TO_PLAY {
                    self.end();
                    return;
                }
                if !self.start_new_day() {
                    return
                }
                continue;
            };
            let g = &mut self.groups[group_idx];
            println!("Hraje skupinka {}", g.name());
            if read_char("Stiskni 'x' pro preskoceni") == Some('x') {
                self.skipped_today = Some(group_idx);
                continue;
            }
            self.played[group_idx] = true;
            g.shop();
        }
    }
}

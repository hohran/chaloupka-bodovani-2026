use crate::{character::Character, util::{read, read_num}};

#[derive(Debug)]
pub struct Day {
    pub money_from_games: Vec<u32>,
    pub characters_bought: Vec<Vec<Character>>,
}

impl Day {
    pub fn new() -> Self {
        Self { money_from_games: vec![], characters_bought: vec![] }
    }

    pub fn encode(&self, i: usize, groups: &Vec<String>) -> String {
        let mut out = format!("Den {i}\n");
        for i in 0..groups.len() {
            out += &format!("{}\n", self.money_from_games[i]);
        }
        for i in 0..groups.len() {
            out += &self.characters_bought[i].iter().map(|c| c.key()).collect::<String>();
            out += "\n";
        }
        out
    }

    pub fn decode(groups: &Vec<String>, input: &mut String) -> Option<Self> {
        let mut lines = input.split('\n');
        let Some(day_line) = lines.next() else {
            return None;
        };
        if !day_line.starts_with("Den") {
            println!("Nezacina");
            return None
        }
        let mut day = Self { money_from_games: vec![0; groups.len()], characters_bought: vec![vec![]; groups.len()] };
        for i in 0..groups.len() {
            day.money_from_games[i] = lines.next().unwrap().parse().unwrap();
        }
        for i in 0..groups.len() {
            let line = lines.next().unwrap();
            for c in line.chars() {
                day.characters_bought[i].push(Character::get_by_key(c).unwrap());
            }
        }
        *input = lines.map(|l| format!("{l}\n")).collect();
        Some(day)
    }
}

#[derive(Debug)]
pub struct Journal {
    pub group_names: Vec<String>,
    pub days: Vec<Day>,
}

impl Journal {
    pub fn new(group_names: Vec<String>) -> Self {
        Self { group_names, days: vec![] }
    }

    fn get_group_index(&self, name: &str) -> usize {
        self.group_names.iter().position(|g| g == name).unwrap()
    }

    pub fn new_day(&mut self) {
        self.days.push(Day::new());
    }

    fn cur_day(&mut self) -> &mut Day {
        self.days.last_mut().unwrap()
    }

    pub fn set_day_money(&mut self, amounts: Vec<u32>) {
        assert!(self.group_names.len() == amounts.len());
        self.cur_day().money_from_games = amounts;
    }

    pub fn set_group_characters_for_today(&mut self, character_lists: Vec<Vec<Character>>) {
        self.cur_day().characters_bought = character_lists;
        if self.days.len() < 1 {
            return
        }
        for i in 0..self.group_names.len() {
            let mut prev = 0;
            for di in 0..self.days.len()-1 {
                prev += self.days[di].characters_bought[i].len();
            }
            self.cur_day().characters_bought[i] = self.cur_day().characters_bought[i][prev..].into();
        }
    }

    pub fn encode(&self) -> String {
        let mut out = self.group_names.join("\n");
        out += "\n";
        out += "\n";
        out += &self.days.iter()
            .enumerate()
            .map(|(i, d)| 
                d.encode(i, &self.group_names))
            .collect::<String>();
        out
    }

    pub fn decode(mut input: String) -> Self {
        let mut group_names = vec![];
        let mut lines = input.lines();
        while let Some(line) = lines.next() {
            if line.trim().is_empty() {
                break;
            }
            group_names.push(line.trim().to_string());
        }
        input = lines.map(|l| format!("{l}\n")).collect();
        let mut out = Self::new(group_names.clone());
        while let Some(day) = Day::decode(&group_names, &mut input) {
            println!("here");
            out.days.push(day);
        }
        println!("done");
        out
    }
}

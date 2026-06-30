use crate::character::Character;

/// What a group earned at the end of a single day, computed from the
/// characters it owns. Used to show the end-of-day summary in the GUI.
#[derive(Debug, Clone, Copy)]
pub struct DayGains {
    pub money: u32,
    pub points: u32,
    pub vojacky_created: u32,
}

#[derive(Debug, Clone)]
pub struct Inventory {
    name: String,
    money: u32,
    points: u32,
    characters: Vec<Character>,
}

impl Inventory {
    pub fn new(name: String) -> Self {
        Self { name, money: 0, points: 0, characters: vec![] }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn money(&self) -> u32 {
        self.money
    }

    pub fn get_final_points(&self) -> u32 {
        let mut points = self.points;
        let number_of_mimozemstan = self.characters.iter().filter(|x| **x == Character::Mimozemstan).count();
        for _ in 0..number_of_mimozemstan { points += self.money / 5; }
        points
    }

    /// End-of-day processing: spawn vojacky, then compute and apply the
    /// money and points the group earned from its characters.
    pub fn end_day(&mut self) -> DayGains {
        // vytvor vojacky
        let number_of_zakladna = self.characters.iter().filter(|x| **x == Character::Zakladna).count();
        for _ in 0..number_of_zakladna { self.characters.push(Character::Vojacek); }

        // spocitej penize
        let mut money: u32 = self.characters.iter().map(|x| x.get_money()).sum();
        if self.characters.contains(&Character::Buzz) { money *= 2 }

        // spocitej body
        let mut points: u32 = self.characters.iter().map(|x| x.get_points()).sum();
        let number_of_panenka = self.characters.iter().filter(|x| **x == Character::Panenka).count();
        for _ in 0..number_of_panenka { points += 2*self.characters.len() as u32 }
        if self.characters.contains(&Character::Woody) { points *= 2 }

        // pricti
        self.money += money;
        self.points += points;

        DayGains { money, points, vojacky_created: number_of_zakladna as u32 }
    }

    pub fn get_money(&mut self, amount: u32) {
        self.money += amount
    }

    /// How many of the given character this group owns.
    pub fn count_of(&self, c: Character) -> usize {
        self.characters.iter().filter(|x| **x == c).count()
    }

    /// Price of the given character with the group's discount applied.
    pub fn price_of(&self, c: Character) -> u32 {
        c.price().saturating_sub(self.get_discount())
    }

    /// Whether the group is allowed to buy the given character right now
    /// (under its limit and can afford it).
    pub fn can_buy(&self, c: Character) -> bool {
        self.count_of(c) < c.limit() as usize && self.money >= self.price_of(c)
    }

    /// Buy a character. Returns whether the purchase succeeded.
    pub fn buy(&mut self, c: Character) -> bool {
        if !self.can_buy(c) {
            return false;
        }
        self.money -= self.price_of(c);
        self.characters.push(c);
        true
    }

    pub fn get_characters(&self) -> Vec<Character> {
        self.characters.clone()
    }

    fn get_discount(&self) -> u32 {
        self.characters.iter().map(|x| x.discount()).sum()
    }
}

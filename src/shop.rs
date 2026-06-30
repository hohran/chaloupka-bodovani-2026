use crate::{character::{CHARACTERS, Character}, util::read_char};

#[derive(Debug, Clone)]
pub struct Inventory {
    name: String,
    money: u32,
    points: u32,
    bought_this_day: u32,
    characters: Vec<Character>,
}

impl Inventory {
    pub fn new(name: String) -> Self {
        Self { name, money: 0, points: 0, characters: vec![], bought_this_day: 0 }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn shop(&mut self) {
        loop {
            let key = self.display_shop();
            println!("Zmacknuto: {key}");
            if key == 'q' {
                println!("Koncim");
                break;
            }
            if key == 'x' {
                self.undo_purchase();
                continue;
            }
            self.buy_character(key);
        }
        self.end_day();
    }

    pub fn get_final_points(&self) -> u32 {
        let mut points = self.points;
        let number_of_mimozemstan = self.characters.iter().filter(|x| **x == Character::Mimozemstan).count();
        for _ in 0..number_of_mimozemstan { points += self.money / 5; }
        points
    }

    fn get_today_money(&self) -> u32 {
        println!("Skupinka {} si na dnes vydelala: ", self.name);
        let mut buf = String::new();
        match std::io::stdin().read_line(&mut buf) {
            Err(e) => panic!("error: {e}"),
            Ok(_) => buf.trim().parse::<u32>().unwrap_or(self.get_today_money())
        }
    }

    pub fn end_day(&mut self) {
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

        println!("Ziskano {money} penez a {points} bodu");
    }

    pub fn get_money(&mut self, amount: u32) {
        self.money += amount
    }

    pub fn buy_character(&mut self, key: char) {
        let c = match Character::get_by_key(key) {
            Some(c) => c,
            None => {
                println!("Zadna hracka nema kod '{key}'");
                return
            }
        };
        if self.characters.iter().filter(|x| **x == c).count() >= c.limit() as usize {
            println!("Bohuzel jsi prekrocil limit postavicky '{}'", c.name());
            return
        }
        let price = c.price() - self.get_discount();
        if self.money < price {
            println!("Bohuzel nemas dostatek penez na nakup postavicky '{}'", c.name());
            return
        }
        self.money -= price;
        self.characters.push(c);
        self.bought_this_day += 1;
        println!("Postavicka '{}' uspesne zakoupena", c.name());
    }

    pub fn get_characters(&self) -> Vec<Character> {
        self.characters.clone()
    }

    fn get_discount(&self) -> u32 {
        self.characters.iter().map(|x| x.discount()).sum()
    }

    fn undo_purchase(&mut self) {
        if self.bought_this_day == 0 {
            println!("Dnesni den nemas zadnou koupenou postavicku");
            return
        }
        self.bought_this_day -= 1;
        let c = self.characters.pop().unwrap();
        let price = c.price() - self.get_discount();
        self.money += price;
        println!("Nakup postavicky '{}' byl zrusen", c.name());
    }

    fn display_shop(&self) -> char {
        println!("Vyber co chces koupit (mas {} penez):", self.money);
        for c in &CHARACTERS {
            println!(" '{}' - {} ({})", c.key(), c.name(), c.price());
        }
        println!("---");
        if self.bought_this_day != 0 {
            println!(" 'x' - Zrusit posledni nakup");
        }
        println!(" 'q' - Ukoncit dnesni nakup");
        let Some(key) = read_char("Tva volba") else {
            println!("Nic nezadano");
            return self.display_shop();
        };
        key
    }
}

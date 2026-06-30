#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Character {
    Ninja,
    Friends,
    Zakladna,
    Prasatko,
    Robot,
    Medvidek,
    Mimozemstan,
    Panenka,
    Buzz,
    Woody,
    Vojacek
}

impl Character {
    pub fn price(&self) -> u32 {
        match self {
            Self::Ninja => 30,
            Self::Friends => 30,
            Self::Zakladna => 50,
            Self::Prasatko => 60,
            Self::Robot => 80,
            Self::Medvidek => 80,
            Self::Mimozemstan => 120,
            Self::Panenka => 120,
            Self::Buzz => 200,
            Self::Woody => 200,
            Self::Vojacek => panic!("vojacek se neda koupit... pouze vytvorit pres zakladnu")
        }
    }

    pub fn key(&self) -> char {
        match self {
            Self::Ninja => '0',
            Self::Friends => '1',
            Self::Zakladna => '2',
            Self::Prasatko => '3',
            Self::Robot => '4',
            Self::Medvidek => '5',
            Self::Mimozemstan => '6',
            Self::Panenka => '7',
            Self::Buzz => '8',
            Self::Woody => '9',
            Self::Vojacek => 'V'
        }
    }

    pub fn name(&self) -> &str {
        match self {
            Self::Ninja => "Ninja",
            Self::Friends => "Friends",
            Self::Zakladna => "Zakladna",
            Self::Prasatko => "Prasatko",
            Self::Robot => "Robot",
            Self::Medvidek => "Medvidek",
            Self::Mimozemstan => "Mimozemstan",
            Self::Panenka => "Panenka",
            Self::Buzz => "Buzz",
            Self::Woody => "Woody",
            Self::Vojacek => "Vojacek"
        }
    }

    pub fn get_by_key(key: char) -> Option<Self> {
        if key == Self::Vojacek.key() {
            return Some(Self::Vojacek);
        }
        CHARACTERS.iter().find(|c| c.key() == key).cloned()
    }

    pub fn limit(&self) -> u32 {
        match self {
            Self::Ninja => 6,
            Self::Friends => 6,
            Self::Zakladna => 3,
            Self::Prasatko => 2,
            Self::Robot => 2,
            Self::Medvidek => 2,
            Self::Mimozemstan => 2,
            Self::Panenka => 2,
            Self::Buzz => 1,
            Self::Woody => 1,
            Self::Vojacek => 1000
        }
    }

// 30💲 Lego Ninjago - Každý den přidá skupince 10💲	Limit: 6
// 30💲 Lego Friends  - Každý den přidá skupince 3💖	Limit: 6
// 50💲 Základna vojáčků - Každý den vytvoří vojáčka, která přidává 
// každý den 1💖	Limit: 3
// 60💲 Prasátko - Všechny hračky jsou levnější o 10💲	Limit: 2
// 80💲 Robot - Každý den přidá skupince 40💲	Limit: 2
// 80💲 Medvídek - Každý den přidá skupince 12💖	Limit: 2
// 120💲 Mimozemšťan - Na konci hry získá 1💖 za každých 5💲	Limit: 2
// 120💲 Panenka - Každý den získá skupince 2💖 za každou hračku	Limit: 2
// 200💲 Buzz - Zdvojnásobuje všechny 💲 získané hračkami	Limit: 1
// 200💲 Woody - Zdvojnásobuje všechny 💖
//

    pub fn get_money(&self) -> u32 {
        match self {
            Self::Ninja => 10,
            Self::Robot => 40,
            _ => 0
        }
    }

    pub fn get_points(&self) -> u32 {
        match self {
            Self::Friends => 3,
            Self::Medvidek => 12,
            Self::Vojacek => 1,
            _ => 0
        }
    }

    pub fn discount(&self) -> u32 {
        match self {
            Self::Prasatko => 10,
            _ => 0
        }
    }
}

pub static CHARACTERS: [Character; 10] = [
    Character::Ninja,
    Character::Friends,
    Character::Zakladna,
    Character::Prasatko,
    Character::Robot,
    Character::Medvidek,
    Character::Mimozemstan,
    Character::Panenka,
    Character::Buzz,
    Character::Woody,
];

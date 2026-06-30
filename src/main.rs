mod character;
mod shop;
mod game;
mod util;
mod journal;
use std::env;

use crate::{game::Game, journal::Journal};
use util::{read, read_num};

static MAX_GROUP_COUNT: usize = 8;

fn get_group_count() -> usize {
    let x = read_num("Napis pocet skupinek").unwrap_or_else(|| get_group_count());
    println!("pocet: {x}");
    x
}

fn get_group_name(names: &Vec<String>, i: usize) -> String {
    let name = read(&format!(" {i}"));
    if name.is_empty() {
        println!("Jmeno nebylo zadano");
        return get_group_name(names, i);
    }
    if names.contains(&name) {
        println!("Jmeno skupinky '{name}' je jiz zabrane");
        return get_group_name(names, i);
    }
    name
}

fn get_group_names() -> Vec<String> {
    let group_count = get_group_count();
    if group_count > MAX_GROUP_COUNT {
        panic!("chyba: maximalni pocet skupinek je {}", MAX_GROUP_COUNT);
    }
    let mut group_names = vec![String::new(); group_count];
    for i in 0..group_count {
        group_names[i] = get_group_name(&group_names, i+1);
    }
    group_names
}

fn initialize_from_file(filepath: &str) -> Game {
    if !std::fs::exists(filepath).unwrap() {
        std::fs::File::create(filepath).unwrap();
        let groups = get_group_names();
        return Game::new(groups);
    }
    let contents = std::fs::read_to_string(filepath).unwrap();
    let journal = Journal::decode(contents);
    if journal.group_names.len() == 0 {
        let groups = get_group_names();
        Game::new(groups)
    } else {
        Game::from_journal(journal)
    }
}

fn main() {
    let filepath = env::args().nth(1).expect("usage: program <filepath>");
    let mut game = initialize_from_file(&filepath);
    game.play();
    game.encode(&filepath);
}

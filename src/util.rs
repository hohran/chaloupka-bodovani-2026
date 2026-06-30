use std::io::Write;

pub fn read(msg: &str) -> String {
    let mut buf = String::new();
    print!("{msg}: ");
    std::io::stdout().flush().unwrap();
    match std::io::stdin().read_line(&mut buf) {
        Err(e) => panic!("error: {e}"),
        Ok(_) => {
            buf.trim().to_string()
        }
    }
}

pub fn read_char(msg: &str) -> Option<char> {
    read(msg).chars().next()
}

pub fn read_num(msg: &str) -> Option<usize> {
    read(msg).parse().ok()
}

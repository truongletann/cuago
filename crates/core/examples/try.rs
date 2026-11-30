//! Thử nhanh chuỗi phím: `cargo run -p cua-core --example try -- "vieetj " "dangwd "`
//! (`<` = Backspace, `~` = Esc).

use cua_core::Engine;

fn main() {
    for keys in std::env::args().skip(1) {
        let mut e = Engine::new();
        let mut screen: Vec<char> = Vec::new();
        for k in keys.chars() {
            let a = match k {
                '<' => e.backspace(),
                '~' => e.escape(),
                c => e.press(c),
            };
            for _ in 0..a.delete {
                screen.pop();
            }
            screen.extend(a.insert.chars());
            if a.pass {
                match k {
                    '<' => {
                        screen.pop();
                    }
                    '~' => {}
                    c => screen.push(c),
                }
            }
        }
        println!("{keys:>14} -> {:?}", screen.iter().collect::<String>());
    }
}

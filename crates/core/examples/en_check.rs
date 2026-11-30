//! In các từ (mỗi dòng một từ trong file) mà engine đổi khác khi gõ + dấu cách:
//! `cargo run -q -p cua-core --example en_check -- words.txt`

use cua_core::Engine;

fn main() {
    let path = std::env::args().nth(1).expect("cần file danh sách từ");
    let text = std::fs::read_to_string(path).expect("không đọc được file");
    for word in text.split_whitespace() {
        let mut e = Engine::new();
        let mut screen: Vec<char> = Vec::new();
        for k in word.chars().chain(Some(' ')) {
            let a = e.press(k);
            for _ in 0..a.delete {
                screen.pop();
            }
            screen.extend(a.insert.chars());
            if a.pass {
                screen.push(k);
            }
        }
        let got: String = screen.iter().collect();
        if got.trim_end() != word {
            println!("{word} -> {}", got.trim_end());
        }
    }
}

//! Day 11 題 1：哪些玩具會跟著游標跑遍全螢幕？
//!
//! 執行你的練習：cargo run --bin q1
//! 參考解答：examples/q1.rs（cargo run --example q1）
//!
//! 定義 enum Toy { Yarn, Laser, Wand }（毛線球、雷射光、逗貓棒），
//! 寫 fn follows_everywhere(t: &Toy) -> bool：雷射光和逗貓棒回傳 true，毛線球回傳 false。
//! 提示：用 match 列出每一種情況（明天會詳細講 match）：
//!   match t {
//!       Toy::Yarn => ...,
//!       Toy::Laser => ...,
//!       Toy::Wand => ...,
//!   }

// 還沒寫完時，有些參數、變體用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, dead_code)]

#[derive(Debug)]
enum Toy {
    Yarn,
    Laser,
    Wand,
}

fn follows_everywhere(t: &Toy) -> bool {
    todo!("題 1：雷射光和逗貓棒回傳 true")
}

fn main() {
    for t in [Toy::Yarn, Toy::Laser, Toy::Wand] {
        println!("{t:?} → {}", follows_everywhere(&t));
    }
}

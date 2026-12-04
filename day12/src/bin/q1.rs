//! Day 12 題 1：替 Mood 選一個表情符號，並故意漏掉一個變體看錯誤
//!
//! 執行你的練習：cargo run --bin q1
//! 參考解答：examples/q1.rs（cargo run --example q1）
//!
//! 寫 fn emoji(m: &Mood) -> &'static str：Sleep → "😴"、Play → "🧶"、Eat → "🍗"。
//! 寫好之後，故意把 Eat 那一格刪掉，執行一次讀錯誤訊息，再加回來。
//! （&'static str 是「寫死在程式裡、一直都在的字串」，第 19 天會解釋 'static。）

// 還沒寫完時，有些參數、欄位用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, dead_code)]

#[derive(Debug)]
enum Toy {
    Yarn,
    Laser,
    Wand,
}

#[derive(Debug)]
enum Mood {
    Sleep,
    Play(Toy),
    Eat { food: String, grams: u32 },
}

fn emoji(m: &Mood) -> &'static str {
    todo!("題 1：用 match 替每一種心情選一個表情符號")
}

fn main() {
    let moods = [
        Mood::Sleep,
        Mood::Play(Toy::Wand),
        Mood::Eat { food: String::from("雞肉罐頭"), grams: 80 },
    ];
    for m in &moods {
        println!("{} {m:?}", emoji(m));
    }
}

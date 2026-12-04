//! Day 13 題 1 參考解答（main.rs）
//!
//! 執行：cargo run --example q1

mod cat; // 讀進旁邊的 cat.rs，成為 cat 模組

use cat::{Mood, Toy}; // 把 cat 模組裡的 Mood、Toy 帶進來，之後不用每次寫 cat::Mood

fn main() {
    let moods = [
        Mood::Sleep,
        Mood::Play(Toy::Laser),
        Mood::Eat { food: String::from("雞肉罐頭"), grams: 80 },
    ];
    for m in &moods {
        match m {
            Mood::Sleep => println!("😴 在睡覺"),
            Mood::Play(toy) => println!("🧶 在玩 {toy:?}"),
            Mood::Eat { food, grams } => println!("🍗 在吃{food}，{grams} 克"),
        }
    }
    // 不用 use 的話，也可以寫完整路徑：
    println!("其他玩具：{:?}、{:?}", cat::Toy::Yarn, cat::Toy::Wand);
}

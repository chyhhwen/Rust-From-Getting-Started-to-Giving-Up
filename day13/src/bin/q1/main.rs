//! Day 13 題 1：把 Mood、Toy 搬到 cat.rs，在 main.rs 用 mod cat; 使用它們
//!
//! 執行你的練習：cargo run --bin q1
//! 參考解答：examples/q1/（cargo run --example q1）
//!
//! 這一題有兩個檔案：這個 main.rs，和旁邊的 cat.rs。
//! 現在 Mood、Toy 都寫在 main.rs 裡，程式可以正常執行。請你：
//!   1. 把 Toy、Mood 兩個 enum 剪下，貼到 cat.rs。
//!   2. 在 cat.rs 裡把它們加上 pub，讓模組外面看得到。
//!   3. 在 main.rs 加上 use cat::{Mood, Toy};（或改寫成 cat::Mood::Sleep 這種完整路徑）。
//!   4. cargo run --bin q1，輸出要跟搬家前一模一樣。

mod cat; // 告訴編譯器：去讀旁邊的 cat.rs，它就是 cat 模組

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
    println!("其他玩具：{:?}、{:?}", Toy::Yarn, Toy::Wand);
}

//! Day 11 題 2：每個變體帶不同資料的 Mood
//!
//! 執行你的練習：cargo run --bin q2
//! 參考解答：examples/q2.rs（cargo run --example q2）
//!
//! 定義 enum Mood：
//!   Sleep                           睡覺，不帶資料
//!   Play(Toy)                       玩耍，帶著在玩的玩具
//!   Eat { food: String, grams: u32 } 吃飯，帶著食物名稱和克數
//! 各建立一個並用 {:?} 印出來（記得在 enum 上面加 #[derive(Debug)]）。

// 還沒寫完時，Toy 的變體還沒用到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(dead_code)]

#[derive(Debug)]
enum Toy {
    Yarn,
    Laser,
    Wand,
}

// 在這裡定義 Mood

fn main() {
    todo!("題 2：定義 Mood，建立三種心情並印出來")
}

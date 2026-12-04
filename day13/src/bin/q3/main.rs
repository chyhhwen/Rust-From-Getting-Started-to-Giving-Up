//! Day 13 題 3（挑戰）：子模組 cat::diary 用 super:: 呼叫父模組的私有函式
//!
//! 執行你的練習：cargo run --bin q3
//! 參考解答：examples/q3/（cargo run --example q3）
//!
//! 檔案結構：
//!   main.rs          ← 這個檔案（mod cat;）
//!   cat.rs           ← cat 模組（pub mod diary; 還有一個私有的 mood_score）
//!   cat/diary.rs     ← cat 的子模組 diary
//! 你要完成的是 cat/diary.rs 裡的 summary。

mod cat;

use cat::Mood;

fn main() {
    let today = [Mood::Sleep, Mood::Play, Mood::Play, Mood::Eat, Mood::Sleep];
    println!("{}", cat::diary::summary(&today));

    // main 不是 cat 的子模組，所以叫不到 cat 的私有函式。打開下一行試試看：
    // println!("{}", cat::mood_score(&Mood::Play));
}

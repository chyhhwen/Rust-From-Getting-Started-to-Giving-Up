//! Day 13 題 3 參考解答（main.rs）
//!
//! 執行：cargo run --example q3

mod cat;

use cat::Mood;

fn main() {
    let today = [Mood::Sleep, Mood::Play, Mood::Play, Mood::Eat, Mood::Sleep];
    println!("{}", cat::diary::summary(&today));

    // println!("{}", cat::mood_score(&Mood::Play));
    // ↑ 打開會得到 error[E0603]: function `mood_score` is private
    //   main 是 cat 的「外人」，看不到 cat 的私有函式；diary 是 cat 的「子模組」，看得到。
}

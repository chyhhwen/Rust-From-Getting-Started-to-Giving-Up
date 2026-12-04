//! Day 9 題 3（挑戰）：清理別人送來的電腦名稱
//!
//! 執行你的練習：cargo run --bin q3
//! 參考解答：examples/q3.rs（cargo run --example q3）
//!
//! 寫 fn clean_name(s: &str) -> String：
//!   1. 去掉控制字元（c.is_control()，例如 \u{7} 響鈴、\t、\n）
//!   2. 最多保留 40 個「字」（不是位元組）
//!   3. 最後去掉頭尾空白（.trim()）
//! 寫完對照 Yarncat 的 link.rs 第 592 行檢查你的答案。
//! 提示：用 for c in s.chars() 一個字一個字處理，用 String::new() 和 push(c) 組出結果。

// 還沒寫完時，有些參數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, dead_code)]

fn clean_name(s: &str) -> String {
    todo!("題 3：清理名稱")
}

fn main() {
    let long = "喵".repeat(50); // 50 個「喵」
    for raw in ["A\u{7}B", "  小明的電腦  ", "\t阿傑\n", long.as_str()] {
        let cleaned = clean_name(raw);
        println!("{raw:?} → {cleaned:?}（{} 個字）", cleaned.chars().count());
    }
}

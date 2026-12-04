//! Day 12 題 2：用守衛替檔案大小分類
//!
//! 執行你的練習：cargo run --bin q2
//! 參考解答：examples/q2.rs（cargo run --example q2）
//!
//! 寫 fn size_label(bytes: u64) -> &'static str：
//!   0 位元組            → "空檔"
//!   小於 1 MB           → "小於 1 MB"
//!   小於 20 MB          → "小於 20 MB"
//!   其他（20 MB 以上）   → "太大"
//! 提示：1 MB = 1024 * 1024 位元組。用 match 加守衛：
//!   match bytes {
//!       0 => ...,
//!       b if b < MB => ...,
//!       ...
//!   }

// 還沒寫完時，有些參數、常數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, dead_code)]

const MB: u64 = 1024 * 1024;

fn size_label(bytes: u64) -> &'static str {
    todo!("題 2：用 match 和守衛分類")
}

fn main() {
    for bytes in [0, 512, MB, 5 * MB, 20 * MB, 25 * MB] {
        println!("{bytes:>9} 位元組 → {}", size_label(bytes));
    }
}

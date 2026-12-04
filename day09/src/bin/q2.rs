//! Day 9 題 2：自己實作 valid_day，檢查日期是不是 YYYY-MM-DD
//!
//! 執行你的練習：cargo run --bin q2
//! 參考解答：examples/q2.rs（cargo run --example q2）
//!
//! 規則（跟 Yarncat main.rs 第 646 行一樣）：長度剛好 10；第 4、7 個位置（從 0 數起）是 '-'；其他位置都是數字。
//! 提示：日期只會是英文數字和 -，可以用 day.as_bytes() 轉成位元組陣列逐一檢查；
//!       b'-' 是「- 這個字元的位元組」，c.is_ascii_digit() 判斷是不是 0～9。

// 還沒寫完時，有些參數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, dead_code)]

fn valid_day(day: &str) -> bool {
    todo!("題 2：檢查 day 是不是 YYYY-MM-DD")
}

fn main() {
    for day in ["2026-12-04", "2026/12/04", "26-12-04"] {
        println!("{day:>10} → {}", valid_day(day));
    }
}

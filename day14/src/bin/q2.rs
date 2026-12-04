//! Day 14 題 2：用 BTreeMap 模擬只留 30 天的日記
//!
//! 執行你的練習：cargo run --bin q2
//! 參考解答：examples/q2.rs（cargo run --example q2）
//!
//! 1. 依序加入 35 天的資料：2026-11-01 到 2026-11-30，再加 2026-12-01 到 2026-12-05。
//!    日期字串可以這樣做：format!("2026-11-{d:02}")（{:02} 表示不足兩位補 0）。
//!    值就放「那天摸了幾次」，隨便給一個數字，例如 d。
//! 2. 每加一天，就檢查：超過 30 天，就用 pop_first() 拿掉最舊的。
//! 3. 最後印出共有幾天、最舊和最新的日期（first_key_value()、last_key_value()）。

// 還沒寫完時，有些變數、常數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, unused_mut, dead_code)]

use std::collections::BTreeMap;

const DIARY_DAYS: usize = 30;

fn main() {
    let mut diary: BTreeMap<String, u64> = BTreeMap::new();
    todo!("題 2：加入 35 天、只留 30 天，印出最舊和最新的日期")
}

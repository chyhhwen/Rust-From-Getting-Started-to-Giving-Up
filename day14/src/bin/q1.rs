//! Day 14 題 1：用 HashMap 統計每個詞出現幾次
//!
//! 執行你的練習：cargo run --bin q1
//! 參考解答：examples/q1.rs（cargo run --example q1）
//!
//! 毛球的「叫聲紀錄」用空白分隔，請統計每個叫聲出現幾次。
//! 提示：
//!   text.split_whitespace()                     一個詞一個詞拿出來（每個都是 &str）
//!   *counts.entry(w.to_string()).or_insert(0) += 1;  有就拿出來加 1，沒有就先放 0 再加 1
//! HashMap 印出來的順序每次都可能不同。想照「第一次出現的順序」印，可以再走一次 text，
//! 用一個 HashSet 記住哪些詞已經印過（insert 回傳 true 表示第一次放進去）。

// 還沒寫完時，有些變數、匯入用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, unused_mut, unused_imports)]

use std::collections::{HashMap, HashSet};

fn main() {
    let text = "喵 呼嚕 喵 哈氣 喵 呼嚕 喵";
    let mut counts: HashMap<String, u32> = HashMap::new();
    todo!("題 1：統計每個叫聲出現幾次並印出來")
}

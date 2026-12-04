//! Day 21 題 3（挑戰，本週複習）：用迭代器算出最近 7 天每個欄位的總和
//!
//! 執行你的練習：cargo run --bin q3
//! 參考解答：examples/q3.rs（cargo run --example q3）
//!
//! 寫 fn summary(days: &Days, n: usize) -> BTreeMap<String, u64>：最近 n 天，每個欄位加總。
//! 提示：
//!   days.values()     走過每一天的「欄位 → 數字」（BTreeMap 照日期由舊到新）
//!   .rev()            反過來，從最新的一天開始
//!   .take(n)          只要前 n 天
//! 再用 for 走過每一天的每個欄位，用 entry(...).or_default() 加進總和。第 30 天會用到這個函式。

// 還沒寫完時，有些參數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, dead_code)]

use std::collections::BTreeMap;

type Days = BTreeMap<String, BTreeMap<String, u64>>;

fn summary(days: &Days, n: usize) -> BTreeMap<String, u64> {
    todo!("題 3：最近 n 天每個欄位的總和")
}

fn main() {
    // 準備 10 天的假日記：2026-11-25 到 2026-12-04
    let mut days: Days = BTreeMap::new();
    for (i, day) in ["11-25", "11-26", "11-27", "11-28", "11-29", "11-30", "12-01", "12-02", "12-03", "12-04"]
        .iter()
        .enumerate()
    {
        let mut fields = BTreeMap::new();
        fields.insert(String::from("pets"), (i + 1) as u64); // 第 1 天摸 1 次……第 10 天摸 10 次
        if i % 2 == 0 {
            fields.insert(String::from("toy_laser_sec"), 60); // 隔天玩一次雷射光
        }
        days.insert(format!("2026-{day}"), fields);
    }

    println!("最近 7 天：{:?}", summary(&days, 7));
    println!("最近 30 天（其實只有 10 天）：{:?}", summary(&days, 30));
    println!("最近 0 天：{:?}", summary(&days, 0));
}

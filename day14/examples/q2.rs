//! Day 14 題 2 參考解答
//!
//! 執行：cargo run --example q2

use std::collections::BTreeMap;

const DIARY_DAYS: usize = 30;

/// 加一天，超過 30 天就剪掉最舊的
fn add_day(diary: &mut BTreeMap<String, u64>, day: String, pets: u64) {
    diary.insert(day, pets);
    while diary.len() > DIARY_DAYS {
        // BTreeMap 照 key 排序。YYYY-MM-DD 照字母排就剛好是照時間排，
        // 所以「最小的 key」就是最舊的一天。
        diary.pop_first();
    }
}

fn main() {
    let mut diary: BTreeMap<String, u64> = BTreeMap::new();

    for d in 1..=30 {
        add_day(&mut diary, format!("2026-11-{d:02}"), d);
    }
    for d in 1..=5 {
        add_day(&mut diary, format!("2026-12-{d:02}"), 30 + d);
    }

    println!("一共加了 35 天，留下 {} 天", diary.len());
    // first_key_value 回傳 Option<(&K, &V)>：日記可能是空的，所以要處理 None。
    if let Some((day, pets)) = diary.first_key_value() {
        println!("最舊：{day}（摸了 {pets} 次）");
    }
    if let Some((day, pets)) = diary.last_key_value() {
        println!("最新：{day}（摸了 {pets} 次）");
    }
}

//! Day 14 題 3 參考解答
//!
//! 執行：cargo run --example q3

use std::collections::{BTreeMap, HashMap};

const DIARY_DAYS: usize = 30;
const DIARY_MAX_ADD: u64 = 3600;

/// 日期 → 欄位 → 次數或秒數
type Days = BTreeMap<String, BTreeMap<String, u64>>;

fn valid_day(day: &str) -> bool {
    let b = day.as_bytes();
    if b.len() != 10 {
        return false;
    }
    for i in 0..10 {
        let ok = if i == 4 || i == 7 { b[i] == b'-' } else { b[i].is_ascii_digit() };
        if !ok {
            return false;
        }
    }
    true
}

fn valid_field(name: &str) -> bool {
    if name.is_empty() || name.len() > 32 {
        return false;
    }
    for c in name.bytes() {
        if !(c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_') {
            return false;
        }
    }
    true
}

fn diary_add(diary: &mut Days, day: &str, add: &HashMap<String, u64>) -> Result<(), String> {
    // 1. 先把所有檢查做完，全部通過才開始改資料：
    //    不會發生「加到一半才發現錯誤，日記只改了一半」的情況。
    if !valid_day(day) {
        return Err(format!("日期不對：{day}"));
    }
    for (k, v) in add {
        if !valid_field(k) || *v > DIARY_MAX_ADD {
            return Err(format!("欄位不對：{k}"));
        }
    }

    // 2. 找到那一天；沒有的話 or_default() 會放進一個空的 BTreeMap。
    let today = diary.entry(day.to_string()).or_default();
    for (k, v) in add {
        let n = today.entry(k.clone()).or_default(); // n 是 &mut u64
        *n = n.saturating_add(*v); // 累計次數寧可卡在上限，也不要繞回 0
    }

    // 3. 只留最近 DIARY_DAYS 天。
    while diary.len() > DIARY_DAYS {
        diary.pop_first();
    }
    Ok(())
}

fn main() {
    let mut diary: Days = BTreeMap::new();

    let mut add = HashMap::new();
    add.insert(String::from("pets"), 3);
    add.insert(String::from("toy_laser_sec"), 40);
    println!("{:?}", diary_add(&mut diary, "2026-12-04", &add));
    println!("{:?}", diary_add(&mut diary, "2026-12-04", &add)); // 同一天再加一次：會累加
    println!("{diary:?}");

    println!("{:?}", diary_add(&mut diary, "2026/12/04", &add));

    let mut bad = HashMap::new();
    bad.insert(String::from("Pets!"), 1);
    println!("{:?}", diary_add(&mut diary, "2026-12-05", &bad));

    let mut too_many = HashMap::new();
    too_many.insert(String::from("pets"), 99999);
    println!("{:?}", diary_add(&mut diary, "2026-12-05", &too_many));

    // 再加 35 天，確認只留 30 天
    let mut one = HashMap::new();
    one.insert(String::from("pets"), 1);
    for d in 1..=31 {
        diary_add(&mut diary, &format!("2027-01-{d:02}"), &one).unwrap();
    }
    for d in 1..=4 {
        diary_add(&mut diary, &format!("2027-02-{d:02}"), &one).unwrap();
    }
    println!("剩下 {} 天，從 {:?} 到 {:?}", diary.len(), diary.keys().next(), diary.keys().last());
}

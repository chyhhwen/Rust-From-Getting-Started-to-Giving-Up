//! Day 14 題 3（挑戰，本週複習）：寫出貓咪日記的 diary_add
//!
//! 執行你的練習：cargo run --bin q3
//! 參考解答：examples/q3.rs（cargo run --example q3）
//!
//! 規則（跟 Yarncat main.rs 第 660–694 行一樣，只是不讀寫檔案）：
//!   1. 日期不是 YYYY-MM-DD：回傳 Err(format!("日期不對：{day}"))
//!   2. 有任何一個欄位名稱不合格，或數字超過 DIARY_MAX_ADD：回傳 Err(format!("欄位不對：{k}"))
//!   3. 找到那一天（沒有就新增一個空的），把每個欄位加上去（用 saturating_add）
//!   4. 超過 DIARY_DAYS 天，就剪掉最舊的
//! 這就是第 29 天專題的核心。

// 還沒寫完時，有些參數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, dead_code)]

use std::collections::{BTreeMap, HashMap};

const DIARY_DAYS: usize = 30;
const DIARY_MAX_ADD: u64 = 3600;

/// 日期 → 欄位 → 次數或秒數
type Days = BTreeMap<String, BTreeMap<String, u64>>;

/// 第 9 天寫過的日期檢查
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

/// 欄位名稱：不能是空的、最多 32 個字元、只能有小寫英文、數字、底線
fn valid_field(name: &str) -> bool {
    todo!("題 3：檢查欄位名稱")
}

fn diary_add(diary: &mut Days, day: &str, add: &HashMap<String, u64>) -> Result<(), String> {
    todo!("題 3：照規則把 add 加進 diary")
}

fn main() {
    let mut diary: Days = BTreeMap::new();

    let mut add = HashMap::new();
    add.insert(String::from("pets"), 3);
    add.insert(String::from("toy_laser_sec"), 40);
    println!("{:?}", diary_add(&mut diary, "2026-12-04", &add));
    println!("{:?}", diary_add(&mut diary, "2026-12-04", &add)); // 同一天再加一次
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

//! 貓咪日記的純邏輯：不碰檔案、不碰命令列，所以很好測試。
//!
//! 練習：完成 top_day（題 2），並在最下面的 mod tests 補上至少三個測試。
//! 執行測試：cargo test（在 day29 資料夾裡）

// 還沒寫完時，有些參數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables)]

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};

/// 只留最近幾天（跟 Yarncat 一樣）
pub const DIARY_DAYS: usize = 30;
/// 一次最多加多少（跟 Yarncat 一樣）
pub const DIARY_MAX_ADD: u64 = 3600;
/// 日記格式的版本（跟 Yarncat 一樣）
pub const DIARY_VERSION: u32 = 1;

/// 日期（YYYY-MM-DD）→ 欄位 → 次數或秒數
pub type Days = BTreeMap<String, BTreeMap<String, u64>>;

/// 跟 Yarncat main.rs 第 633–639 行一樣的檔案格式，所以可以直接讀寫毛球貓真正的 diary.json
#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Diary {
    pub version: u32,
    pub days: Days,
}

/// 日期要是 YYYY-MM-DD（Yarncat 第 646–650 行）
pub fn valid_day(day: &str) -> bool {
    let b = day.as_bytes();
    b.len() == 10
        && b.iter().enumerate().all(|(i, c)| if i == 4 || i == 7 { *c == b'-' } else { c.is_ascii_digit() })
}

/// 欄位名稱只收小寫英文、數字、底線（Yarncat 第 653–655 行）
pub fn valid_field(name: &str) -> bool {
    !name.is_empty() && name.len() <= 32 && name.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_')
}

/// 把命令列的 "pets=3" 拆成 ("pets", 3)（第 12 天題 3 的寫法）
pub fn parse_pair(arg: &str) -> Result<(String, u64), String> {
    let Some((key, value)) = arg.split_once('=') else {
        return Err(format!("要寫成 欄位=數字：{arg}"));
    };
    let Ok(n) = value.parse::<u64>() else {
        return Err(format!("不是數字：{arg}"));
    };
    Ok((key.to_string(), n))
}

/// 把 add 加進那一天（第 14 天題 3 寫過）
pub fn diary_add(days: &mut Days, day: &str, add: &HashMap<String, u64>) -> Result<(), String> {
    if !valid_day(day) {
        return Err(format!("日期不對：{day}"));
    }
    if let Some((k, _)) = add.iter().find(|(k, v)| !valid_field(k) || **v > DIARY_MAX_ADD) {
        return Err(format!("欄位不對：{k}"));
    }
    let today = days.entry(day.to_string()).or_default();
    for (k, v) in add {
        let n = today.entry(k.clone()).or_default();
        *n = n.saturating_add(*v);
    }
    while days.len() > DIARY_DAYS {
        days.pop_first();
    }
    Ok(())
}

/// 最近 n 天每個欄位的總和（第 21 天題 3 寫過）
pub fn summary(days: &Days, n: usize) -> BTreeMap<String, u64> {
    let mut total = BTreeMap::new();
    for fields in days.values().rev().take(n) {
        for (k, v) in fields {
            let t: &mut u64 = total.entry(k.clone()).or_default();
            *t = t.saturating_add(*v);
        }
    }
    total
}

/// 題 2：field 這個欄位最多的是哪一天、多少。日記裡完全沒有這個欄位就回傳 None。
/// 一樣多的時候，回傳比較新的那一天。
/// 提示：走過 days.iter()，每一天用 fields.get(field) 取出數字。
pub fn top_day<'a>(days: &'a Days, field: &str) -> Option<(&'a str, u64)> {
    todo!("題 2：找出 field 最多的那一天")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_then_summary() {
        let mut days = Days::new();
        let add = HashMap::from([(String::from("pets"), 3)]);
        diary_add(&mut days, "2026-12-04", &add).unwrap();
        diary_add(&mut days, "2026-12-04", &add).unwrap();
        assert_eq!(summary(&days, 7).get("pets"), Some(&6));
    }

    // 在這裡補上至少三個測試，例如：
    //   - 日期格式不對會回傳 Err
    //   - 加了 31 天，只留下 30 天
    //   - summary 只算最近 n 天
    //   - top_day 找得到最多的那天；沒有這個欄位時回傳 None
}

//! 第 29 天參考解答：貓咪日記的純邏輯（不碰檔案、不碰命令列）
//!
//! 執行測試：在 day29/solution 資料夾裡 cargo test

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

/// 跟 Yarncat main.rs 第 633–639 行一樣的檔案格式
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

/// 把命令列的 "pets=3" 拆成 ("pets", 3)
pub fn parse_pair(arg: &str) -> Result<(String, u64), String> {
    let Some((key, value)) = arg.split_once('=') else {
        return Err(format!("要寫成 欄位=數字：{arg}"));
    };
    let Ok(n) = value.parse::<u64>() else {
        return Err(format!("不是數字：{arg}"));
    };
    Ok((key.to_string(), n))
}

/// 把 add 加進那一天，只留最近 DIARY_DAYS 天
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

/// 最近 n 天每個欄位的總和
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

/// field 這個欄位最多的是哪一天、多少；一樣多時取比較新的那天。日記裡沒有這個欄位就回傳 None。
/// 兩個參照參數、回傳參照：要標生命週期（第 19 天），回傳的日期借自 days，跟 field 無關。
pub fn top_day<'a>(days: &'a Days, field: &str) -> Option<(&'a str, u64)> {
    let mut best: Option<(&str, u64)> = None;
    // days 照日期由舊到新排；用 >= 比較，一樣多的時候後面（比較新）的會蓋掉前面的
    for (day, fields) in days {
        if let Some(&n) = fields.get(field) {
            if best.is_none_or(|(_, b)| n >= b) {
                best = Some((day.as_str(), n));
            }
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    fn add(days: &mut Days, day: &str, pairs: &[(&str, u64)]) {
        let map: HashMap<String, u64> = pairs.iter().map(|(k, v)| (k.to_string(), *v)).collect();
        diary_add(days, day, &map).unwrap();
    }

    #[test]
    fn add_then_summary() {
        let mut days = Days::new();
        add(&mut days, "2026-12-04", &[("pets", 3)]);
        add(&mut days, "2026-12-04", &[("pets", 3)]);
        assert_eq!(summary(&days, 7).get("pets"), Some(&6));
    }

    #[test]
    fn rejects_bad_input() {
        let mut days = Days::new();
        let ok = HashMap::from([(String::from("pets"), 1)]);
        assert!(diary_add(&mut days, "2026/12/04", &ok).is_err());
        let bad_field = HashMap::from([(String::from("Pets"), 1)]);
        assert!(diary_add(&mut days, "2026-12-04", &bad_field).is_err());
        let too_many = HashMap::from([(String::from("pets"), DIARY_MAX_ADD + 1)]);
        assert!(diary_add(&mut days, "2026-12-04", &too_many).is_err());
        assert!(days.is_empty(), "失敗的時候不能改到日記");
    }

    #[test]
    fn keeps_only_30_days() {
        let mut days = Days::new();
        for d in 1..=31 {
            add(&mut days, &format!("2026-12-{d:02}"), &[("pets", 1)]);
        }
        add(&mut days, "2027-01-01", &[("pets", 1)]);
        assert_eq!(days.len(), DIARY_DAYS);
        assert_eq!(days.keys().next().map(String::as_str), Some("2026-12-03"));
    }

    #[test]
    fn summary_counts_recent_days_only() {
        let mut days = Days::new();
        for d in 1..=10 {
            add(&mut days, &format!("2026-12-{d:02}"), &[("pets", d)]);
        }
        assert_eq!(summary(&days, 3).get("pets"), Some(&(8 + 9 + 10)));
        assert!(summary(&days, 0).is_empty());
        assert!(summary(&Days::new(), 7).is_empty());
    }

    #[test]
    fn top_day_finds_the_most() {
        let mut days = Days::new();
        add(&mut days, "2026-12-01", &[("pets", 5)]);
        add(&mut days, "2026-12-02", &[("pets", 9), ("purr_sec", 30)]);
        add(&mut days, "2026-12-03", &[("pets", 9)]);
        add(&mut days, "2026-12-04", &[("purr_sec", 60)]);
        assert_eq!(top_day(&days, "pets"), Some(("2026-12-03", 9))); // 一樣多，取比較新的
        assert_eq!(top_day(&days, "purr_sec"), Some(("2026-12-04", 60)));
        assert_eq!(top_day(&days, "boo"), None);
    }

    #[test]
    fn parse_pair_works() {
        assert_eq!(parse_pair("pets=3"), Ok((String::from("pets"), 3)));
        assert!(parse_pair("pets").is_err());
        assert!(parse_pair("pets=abc").is_err());
    }

    #[test]
    fn reads_yarncat_format() {
        // Yarncat 寫出來的格式：多一個不認得的欄位也讀得進來，缺的欄位用預設值
        let text = r#"{ "version": 1, "days": { "2026-10-23": { "pets": 12, "purr_sec": 95 } } }"#;
        let diary: Diary = serde_json::from_str(text).unwrap();
        assert_eq!(diary.version, 1);
        assert_eq!(summary(&diary.days, 7).get("pets"), Some(&12));
    }
}

//! Day 30 題 2 參考解答：summary 的三個測試
//!
//! 執行測試：cargo test --example q2
//! mod tests 的內容跟 yarncat-patch/main-rs.patch 裡加進 Yarncat 的測試一模一樣。

use std::collections::BTreeMap;

const DIARY_DAYS: usize = 30;

fn summary(days: &BTreeMap<String, BTreeMap<String, u64>>, n: usize) -> BTreeMap<String, u64> {
    let mut total = BTreeMap::new();
    for fields in days.values().rev().take(n) {
        for (k, v) in fields {
            let t: &mut u64 = total.entry(k.clone()).or_default();
            *t = t.saturating_add(*v);
        }
    }
    total
}

fn main() {
    println!("這一題要用 cargo test --example q2 執行測試。");
    println!("空日記最近 {DIARY_DAYS} 天的總和：{:?}", summary(&BTreeMap::new(), DIARY_DAYS));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 一天的紀錄：[("pets", 3)] → {"pets": 3}
    fn day(fields: &[(&str, u64)]) -> BTreeMap<String, u64> {
        fields.iter().map(|(k, v)| (k.to_string(), *v)).collect()
    }

    #[test]
    fn summary_of_empty_diary() {
        assert!(summary(&BTreeMap::new(), 7).is_empty());
    }

    #[test]
    fn summary_with_fewer_days_than_asked() {
        let mut days = BTreeMap::new();
        days.insert("2026-12-02".to_string(), day(&[("pets", 1)]));
        let busy = day(&[("pets", 2), ("purr_sec", 30)]);
        days.insert("2026-12-03".to_string(), busy);
        days.insert("2026-12-04".to_string(), day(&[("pets", 3)]));
        let total = summary(&days, 7);
        assert_eq!(total.get("pets"), Some(&6));
        assert_eq!(total.get("purr_sec"), Some(&30));
    }

    #[test]
    fn summary_counts_only_recent_days() {
        let mut days = BTreeMap::new();
        for d in 1..=30 {
            days.insert(format!("2026-11-{d:02}"), day(&[("pets", 1)]));
        }
        for d in 1..=5 {
            days.insert(format!("2026-12-{d:02}"), day(&[("pets", 10)]));
        }
        // 最近 7 天：12/1～12/5 各 10 次，加上 11/29、11/30 各 1 次
        assert_eq!(summary(&days, 7).get("pets"), Some(&(5 * 10 + 2)));
        // 最近 30 天：12/1～12/5 的 50 次，加上 11/6～11/30 的 25 次
        assert_eq!(summary(&days, DIARY_DAYS).get("pets"), Some(&(5 * 10 + 25)));
    }
}

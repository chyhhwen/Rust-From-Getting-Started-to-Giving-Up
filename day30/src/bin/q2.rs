//! Day 30 題 2：替 summary 寫三個測試
//!
//! 執行你的測試：cargo test --bin q2
//! 參考解答：examples/q2.rs（cargo test --example q2）
//! 這三個測試寫好之後，要原封不動地放進 Yarncat main.rs 底部的 #[cfg(test)] mod tests（見 README）。
//!
//! 三個測試：
//!   1. 空日記：summary 回傳空的
//!   2. 日記只有 3 天，但問 7 天：三天全部加起來
//!   3. 日記超過 30 天：只算最近 n 天

// 還沒寫完時，有些函式用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(dead_code)]

use std::collections::BTreeMap;

const DIARY_DAYS: usize = 30;

/// 要測的函式（跟要加進 Yarncat 的版本一模一樣）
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
    println!("這一題要用 cargo test --bin q2 執行測試。");
    println!("空日記最近 {DIARY_DAYS} 天的總和：{:?}", summary(&BTreeMap::new(), DIARY_DAYS));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 小工具：一天的紀錄，[("pets", 3)] → {"pets": 3}
    fn day(fields: &[(&str, u64)]) -> BTreeMap<String, u64> {
        fields.iter().map(|(k, v)| (k.to_string(), *v)).collect()
    }

    #[test]
    fn summary_of_empty_diary() {
        todo!("題 2：空日記")
    }

    #[test]
    fn summary_with_fewer_days_than_asked() {
        todo!("題 2：只有 3 天但問 7 天")
    }

    #[test]
    fn summary_counts_only_recent_days() {
        todo!("題 2：超過 30 天，只算最近 n 天")
    }
}

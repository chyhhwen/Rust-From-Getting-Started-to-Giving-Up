//! Day 21 題 3 參考解答
//!
//! 執行：cargo run --example q3

use std::collections::BTreeMap;

type Days = BTreeMap<String, BTreeMap<String, u64>>;

/// 最近 n 天每個欄位的總和
fn summary(days: &Days, n: usize) -> BTreeMap<String, u64> {
    let mut total = BTreeMap::new();
    // values() 照 key（日期）由舊到新；rev() 反過來從最新的開始；take(n) 只拿 n 天。
    for fields in days.values().rev().take(n) {
        for (k, v) in fields {
            let t: &mut u64 = total.entry(k.clone()).or_default();
            *t = t.saturating_add(*v);
        }
    }
    total
}

/// 另一種寫法：整個用迭代器（fold 是「一邊走一邊累積」）。兩種結果一樣，選你覺得好讀的。
fn summary_fold(days: &Days, n: usize) -> BTreeMap<String, u64> {
    days.values()
        .rev()
        .take(n)
        .flat_map(|fields| fields.iter()) // 把「每天的欄位」攤平成一長串 (欄位, 數字)
        .fold(BTreeMap::new(), |mut total, (k, v)| {
            *total.entry(k.clone()).or_default() += *v;
            total
        })
}

fn main() {
    let mut days: Days = BTreeMap::new();
    for (i, day) in ["11-25", "11-26", "11-27", "11-28", "11-29", "11-30", "12-01", "12-02", "12-03", "12-04"]
        .iter()
        .enumerate()
    {
        let mut fields = BTreeMap::new();
        fields.insert(String::from("pets"), (i + 1) as u64);
        if i % 2 == 0 {
            fields.insert(String::from("toy_laser_sec"), 60);
        }
        days.insert(format!("2026-{day}"), fields);
    }

    for n in [7, 30, 0] {
        assert_eq!(summary(&days, n), summary_fold(&days, n));
    }
    println!("最近 7 天：{:?}", summary(&days, 7));
    println!("最近 30 天（其實只有 10 天）：{:?}", summary(&days, 30));
    println!("最近 0 天：{:?}", summary(&days, 0));
}

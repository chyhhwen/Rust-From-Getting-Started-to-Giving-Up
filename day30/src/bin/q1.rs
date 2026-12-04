//! Day 30 題 1 的暖身：先在 Tauri 外面把 diary_summary 的邏輯寫好
//!
//! 執行你的練習：cargo run --bin q1
//! 參考解答：examples/q1.rs（cargo run --example q1）
//! 讀你自己的日記：cargo run --example q1 -- "C:\Users\你的名字\Pictures\YarnCat\diary.json"
//!
//! 真正的題 1 是修改 Yarncat（見 README）。編譯 Tauri 要好幾分鐘，
//! 所以先在這裡把「讀檔 → 解析 → 最近 N 天加總」寫好、測好，再搬進 Yarncat 的 main.rs。
//!
//! 寫 fn diary_summary_from_file(path: &Path, days: usize) -> BTreeMap<String, u64>：
//!   1. 讀檔、解析成 Diary；讀不到或格式壞了，就當成空的日記（跟 Yarncat 的 diary_add 一樣）
//!   2. days 最多 DIARY_DAYS（不信任呼叫的人送來的數字）
//!   3. 回傳 summary(&diary.days, days)

// 還沒寫完時，有些參數、匯入用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, unused_imports, dead_code)]

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

const DIARY_DAYS: usize = 30;

/// 跟 Yarncat main.rs 第 633–639 行一樣
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Diary {
    version: u32,
    days: BTreeMap<String, BTreeMap<String, u64>>,
}

/// 第 29 天的 summary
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

fn diary_summary_from_file(path: &Path, days: usize) -> BTreeMap<String, u64> {
    todo!("題 1 暖身：讀檔、解析、加總")
}

fn main() -> std::io::Result<()> {
    // 有給路徑就讀那個檔；沒給就在暫存資料夾做一本 10 天的假日記
    let path = match std::env::args().nth(1) {
        Some(p) => PathBuf::from(p),
        None => {
            let p = std::env::temp_dir().join("yarncat_day30_diary.json");
            let mut text = String::from(r#"{ "version": 1, "days": {"#);
            for d in 1..=10 {
                if d > 1 {
                    text.push(',');
                }
                text.push_str(&format!(r#" "2026-11-{:02}": {{ "pets": {d}, "purr_sec": 30 }}"#, 20 + d));
            }
            text.push_str(" } }");
            std::fs::write(&p, text)?;
            p
        }
    };
    println!("讀取：{}", path.display());
    println!("最近 7 天：{:?}", diary_summary_from_file(&path, 7));
    println!("要 100 天（最多只給 30 天）：{:?}", diary_summary_from_file(&path, 100));
    println!("檔案不存在：{:?}", diary_summary_from_file(Path::new("沒有這個檔案.json"), 7));
    Ok(())
}

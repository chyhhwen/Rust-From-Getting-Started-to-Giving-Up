//! Day 30 題 1 暖身的參考解答：Tauri 指令 diary_summary 的邏輯，先在 Tauri 外面寫好
//!
//! 執行：cargo run --example q1
//! 讀你自己的日記：cargo run --example q1 -- "C:\Users\你的名字\Pictures\YarnCat\diary.json"
//! （只會讀，不會改動那個檔案）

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

/// 跟 README 裡要加進 Yarncat 的 diary_summary 一模一樣，只差在：
/// Tauri 版用 diary_path(&app) 找檔案、回傳 Result（找不到圖片資料夾時才是 Err）
fn diary_summary_from_file(path: &Path, days: usize) -> BTreeMap<String, u64> {
    let diary: Diary = std::fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default(); // 讀不到或壞掉：當成空的日記，不讓狀態視窗出錯
    summary(&diary.days, days.min(DIARY_DAYS)) // 前端送來的數字不能全信：最多 30 天
}

fn main() -> std::io::Result<()> {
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

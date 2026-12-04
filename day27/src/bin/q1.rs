//! Day 27 題 1：先寫暫存檔，再改名
//!
//! 執行你的練習：cargo run --bin q1
//! 參考解答：examples/q1.rs（cargo run --example q1）
//!
//! 寫 fn save_atomic(path: &Path, text: &str) -> std::io::Result<()>：
//!   1. 暫存檔的路徑：path.with_extension("json.tmp")（跟 Yarncat 一樣）
//!   2. std::fs::write 寫到暫存檔
//!   3. std::fs::rename 把暫存檔改名成 path（舊檔會被取代）
//! 全程用 ? 把錯誤往上丟。

// 還沒寫完時，有些參數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, dead_code)]

use std::path::Path;

fn save_atomic(path: &Path, text: &str) -> std::io::Result<()> {
    todo!("題 1：暫存檔加改名")
}

fn main() -> std::io::Result<()> {
    let dir = std::env::temp_dir().join("yarncat_day27");
    std::fs::create_dir_all(&dir)?;
    let path = dir.join("diary.json");

    save_atomic(&path, r#"{ "pets": 3 }"#)?;
    println!("第一次存檔：{}", std::fs::read_to_string(&path)?);
    save_atomic(&path, r#"{ "pets": 5 }"#)?;
    println!("第二次存檔：{}", std::fs::read_to_string(&path)?);
    println!("暫存檔還在嗎？{}", path.with_extension("json.tmp").exists());
    Ok(())
}

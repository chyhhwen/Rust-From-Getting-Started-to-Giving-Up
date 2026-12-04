//! Day 15 題 3（挑戰）：只收「純檔名」，拒絕任何帶路徑的名字
//!
//! 執行你的練習：cargo run --bin q3
//! 參考解答：examples/q3.rs（cargo run --example q3）
//!
//! 仿照 Yarncat 的 read_picture（main.rs 第 98 行）：
//!   if Path::new(&name).file_name() != Some(OsStr::new(&name)) { return Err(...); }
//! 寫 fn safe_name(name: &str) -> Result<&str, String>：是純檔名就回傳 Ok(name)，否則 Err("不是檔名：…")。
//! 寫完後跟練習檔裡的「黑名單」版本比較，想一想：為什麼「只收檔名」比「檢查有沒有 ..」更安全？

// 還沒寫完時，有些參數、匯入用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, unused_imports, dead_code)]

use std::ffi::OsStr;
use std::path::Path;

/// 白名單：只接受「整個名字就是一個檔名」
fn safe_name(name: &str) -> Result<&str, String> {
    todo!("題 3：只收純檔名")
}

/// 黑名單：列出危險的字元，有就拒絕（這是比較不安全的做法，留著給你比較）
fn safe_name_blacklist(name: &str) -> Result<&str, String> {
    if name.contains('/') || name.contains('\\') || name.contains("..") {
        Err(format!("黑名單拒絕：{name}"))
    } else {
        Ok(name)
    }
}

fn main() {
    // r"..." 是 raw string：裡面的反斜線不是跳脫字元，寫 Windows 路徑很方便
    for name in ["cat.png", "../secret.txt", "photos/cat.png", r"..\secret.txt", ".", "", "C:secret.txt"] {
        println!("{name:?}");
        println!("  白名單：{:?}", safe_name(name));
        println!("  黑名單：{:?}", safe_name_blacklist(name));
    }
}

//! 貓咪日記命令列工具：讀命令列參數、讀寫 JSON 檔、印出結果。
//! 真正的計算都交給 lib.rs（use diary::...）。
//!
//! 用法（在 day29 資料夾裡，cargo run 和參數之間要加 --）：
//!   cargo run -- add 2026-12-04 pets=3 toy_laser_sec=40
//!   cargo run -- show 7
//!   cargo run -- top
//!   cargo run -- --file 我的測試.json show 7
//!
//! 題 1：完成 add 和 show；參數格式錯誤時印出用法，並以 std::process::exit(2) 結束。
//! 題 2：完成 top：最近 30 天裡，pets（被摸的次數）最多的是哪一天。
//! 題 3：沒有 --file 時，預設讀「圖片\YarnCat\diary.json」（見 default_path）。

// 還沒寫完時，有些參數、匯入、函式用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, unused_mut, unused_imports, dead_code)]

use diary::{diary_add, parse_pair, summary, top_day, Diary, DIARY_DAYS, DIARY_VERSION};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::exit;

const USAGE: &str = "用法：
  diary [--file 路徑] add YYYY-MM-DD 欄位=數字 [欄位=數字……]
  diary [--file 路徑] show 天數
  diary [--file 路徑] top";

/// 印出用法並結束程式。回傳型別 ! 表示「這個函式永遠不會回來」。
fn usage() -> ! {
    eprintln!("{USAGE}"); // eprintln! 印到「標準錯誤」，錯誤訊息習慣印在這裡
    exit(2)
}

/// 讀日記：讀不到或格式壞了，就從空的日記開始（照 Yarncat diary_add 第 673–676 行）
fn load(path: &Path) -> Diary {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

/// 寫日記：先寫暫存檔再改名（第 27 天）
fn save(path: &Path, diary: &Diary) -> Result<(), String> {
    let text = serde_json::to_string_pretty(diary).map_err(|e| e.to_string())?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, text).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, path).map_err(|e| e.to_string())
}

/// 題 3：Windows 用環境變數 USERPROFILE、macOS 用 HOME，組出 圖片/YarnCat/diary.json
fn default_path() -> Option<PathBuf> {
    todo!("題 3：組出預設的日記路徑")
}

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect(); // skip(1)：第 0 個是程式自己的路徑

    // 題 3：處理 --file 路徑（處理完就從 args 裡拿掉，剩下的才是指令）
    let path: PathBuf = PathBuf::from("diary.json"); // 先暫時用目前資料夾的 diary.json，做題 3 時再改

    let mut diary = load(&path);
    match args.first().map(String::as_str) {
        Some("add") => todo!("題 1：add 日期 欄位=數字……"),
        Some("show") => todo!("題 1：show 天數"),
        Some("top") => todo!("題 2：top"),
        _ => usage(),
    }
}

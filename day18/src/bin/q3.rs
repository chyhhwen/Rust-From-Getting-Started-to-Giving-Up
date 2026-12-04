//! Day 18 題 3（挑戰）：仿照 Yarncat 的 Settings 讀寫 JSON 設定檔
//!
//! 執行你的練習：cargo run --bin q3
//! 參考解答：examples/q3.rs（cargo run --example q3）
//!
//! 這一天的 Cargo.toml 已經加好 serde 和 serde_json（第一次編譯會下載套件，需要網路）。
//! 請完成：
//!   1. 替 Settings 加上 #[derive(Debug, Clone, Serialize, Deserialize)] 和 #[serde(default)]。
//!   2. 手寫 impl Default for Settings：coat 是 None、furniture 是空的、diary 是 true。
//!   3. 完成 save 和 load。load 讀不到或格式不對時，就用預設值（照 Yarncat 的 load_settings）。
//! main 已經寫好：存一次、讀回來；再讀一個缺欄位的 JSON 和一個壞掉的 JSON。

// 還沒寫完時，有些參數、匯入用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, unused_imports, dead_code)]

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

// 第 1 步：在這裡加上 derive 和 #[serde(default)]
#[derive(Debug)]
struct Settings {
    coat: Option<String>,
    furniture: BTreeMap<String, bool>,
    diary: bool,
}

// 第 2 步：手寫 Default（diary 預設要是 true，自動產生的會是 false）
impl Default for Settings {
    fn default() -> Self {
        todo!("題 3：預設設定")
    }
}

/// 第 3 步：存成 JSON。提示：serde_json::to_string_pretty(s) 會回傳 Result<String, _>
fn save(path: &Path, s: &Settings) -> Result<(), String> {
    todo!("題 3：存檔")
}

/// 第 3 步：讀 JSON，失敗就用預設值。提示：std::fs::read_to_string(path).ok().and_then(...)
fn load(path: &Path) -> Settings {
    todo!("題 3：讀檔")
}

fn main() -> Result<(), String> {
    let dir = std::env::temp_dir();

    let mut s = Settings::default();
    s.coat = Some(String::from("orange"));
    s.furniture.insert(String::from("tree"), false);
    let path = dir.join("yarncat_day18_settings.json");
    save(&path, &s)?;
    println!("存好了：{}", std::fs::read_to_string(&path).map_err(|e| e.to_string())?);
    println!("讀回來：{:?}", load(&path));

    let old = dir.join("yarncat_day18_old.json");
    std::fs::write(&old, r#"{ "coat": "gray" }"#).map_err(|e| e.to_string())?;
    println!("缺欄位：{:?}", load(&old));

    let broken = dir.join("yarncat_day18_broken.json");
    std::fs::write(&broken, "{ 這不是 JSON").map_err(|e| e.to_string())?;
    println!("壞掉的：{:?}", load(&broken));
    Ok(())
}

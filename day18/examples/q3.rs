//! Day 18 題 3 參考解答
//!
//! 執行：cargo run --example q3

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

// derive 一次拿到四張「證照」：能印（Debug）、能複製（Clone）、能轉成 JSON（Serialize）、能從 JSON 讀回（Deserialize）。
// #[serde(default)]：JSON 裡缺的欄位，用 Default 的值補上。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
struct Settings {
    /// 毛色；None 是沒選過
    coat: Option<String>,
    /// 家具擺不擺出來
    furniture: BTreeMap<String, bool>,
    /// 記不記貓咪日記，預設要記
    diary: bool,
}

// 為什麼不 derive(Default)？因為自動產生的 bool 預設是 false，但我們要 diary 預設是 true。
impl Default for Settings {
    fn default() -> Self {
        Settings { coat: None, furniture: BTreeMap::new(), diary: true }
    }
}

fn save(path: &Path, s: &Settings) -> Result<(), String> {
    let text = serde_json::to_string_pretty(s).map_err(|e| e.to_string())?;
    std::fs::write(path, text).map_err(|e| e.to_string())
}

/// 跟 Yarncat 的 load_settings 一樣：任何一步失敗，就用預設值
fn load(path: &Path) -> Settings {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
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

    // 舊版的設定檔只有 coat：其他欄位用 Default 補上，diary 是 true 而不是 false。
    let old = dir.join("yarncat_day18_old.json");
    std::fs::write(&old, r#"{ "coat": "gray" }"#).map_err(|e| e.to_string())?;
    println!("缺欄位：{:?}", load(&old));

    // 壞掉的檔案：解析失敗，整份用預設值，程式照樣開得起來。
    let broken = dir.join("yarncat_day18_broken.json");
    std::fs::write(&broken, "{ 這不是 JSON").map_err(|e| e.to_string())?;
    println!("壞掉的：{:?}", load(&broken));
    Ok(())
}

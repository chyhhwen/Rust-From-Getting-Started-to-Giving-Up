//! 第 29 天參考解答：貓咪日記命令列工具
//!
//! 用法（在 day29/solution 資料夾裡）：
//!   cargo run -- --file 測試.json add 2026-12-04 pets=3 toy_laser_sec=40
//!   cargo run -- --file 測試.json show 7
//!   cargo run -- --file 測試.json top
//!   cargo run -- show 7        （不加 --file：讀毛球貓真正的日記，見 default_path）

use diary_solution::{diary_add, parse_pair, summary, top_day, Diary, DIARY_DAYS, DIARY_VERSION};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::exit;

const USAGE: &str = "用法：
  diary [--file 路徑] add YYYY-MM-DD 欄位=數字 [欄位=數字……]
  diary [--file 路徑] show 天數
  diary [--file 路徑] top";

/// 印出用法並結束程式。回傳型別 ! 表示「這個函式永遠不會回來」。
fn usage() -> ! {
    eprintln!("{USAGE}");
    exit(2)
}

/// 印出錯誤並結束程式
fn fail(msg: &str) -> ! {
    eprintln!("錯誤：{msg}");
    exit(1)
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

/// 預設的日記路徑：Windows 是 %USERPROFILE%\Pictures\YarnCat\diary.json，
/// macOS 是 $HOME/Pictures/YarnCat/diary.json（第 28 天的 cfg）。
/// 注意：如果「圖片」資料夾被 OneDrive 之類的工具搬到別的地方，這裡就找不到，請改用 --file。
fn default_path() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    let home = std::env::var_os("USERPROFILE")?;
    #[cfg(not(target_os = "windows"))]
    let home = std::env::var_os("HOME")?;
    Some(PathBuf::from(home).join("Pictures").join("YarnCat").join("diary.json"))
}

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();

    // --file 路徑：可以放在任何位置，處理完就從 args 拿掉，剩下的才是指令
    let path = match args.iter().position(|a| a == "--file") {
        Some(i) => {
            if i + 1 >= args.len() {
                usage();
            }
            let p = PathBuf::from(args.remove(i + 1));
            args.remove(i);
            p
        }
        None => default_path().unwrap_or_else(|| fail("找不到使用者資料夾，請用 --file 指定日記檔")),
    };

    let mut diary = load(&path);
    match args.first().map(String::as_str) {
        // diary add 2026-12-04 pets=3 toy_laser_sec=40
        Some("add") => {
            let [_, day, pairs @ ..] = args.as_slice() else {
                usage();
            };
            if pairs.is_empty() {
                usage();
            }
            let mut add: HashMap<String, u64> = HashMap::new();
            for arg in pairs {
                let (k, v) = parse_pair(arg).unwrap_or_else(|e| fail(&e));
                *add.entry(k).or_default() += v; // 同一個欄位寫兩次就加起來
            }
            diary_add(&mut diary.days, day, &add).unwrap_or_else(|e| fail(&e));
            diary.version = DIARY_VERSION;
            save(&path, &diary).unwrap_or_else(|e| fail(&e));
            println!("已寫入 {}（{day}）", path.display());
        }
        // diary show 7
        Some("show") => {
            let [_, n] = args.as_slice() else {
                usage();
            };
            let Ok(n) = n.parse::<usize>() else {
                usage();
            };
            let n = n.min(DIARY_DAYS);
            let total = summary(&diary.days, n);
            if total.is_empty() {
                println!("最近 {n} 天沒有紀錄");
            }
            for (k, v) in &total {
                println!("{k:>16}  {v}");
            }
        }
        // diary top
        Some("top") => {
            if args.len() != 1 {
                usage();
            }
            match top_day(&diary.days, "pets") {
                Some((day, n)) => println!("最近 {DIARY_DAYS} 天裡，{day} 被摸了 {n} 次，是最多的一天"),
                None => println!("日記裡還沒有摸貓的紀錄"),
            }
        }
        _ => usage(),
    }
}

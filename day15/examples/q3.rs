//! Day 15 題 3 參考解答
//!
//! 執行：cargo run --example q3

use std::ffi::OsStr;
use std::path::Path;

/// 白名單：只接受「整個名字就是一個檔名」
fn safe_name(name: &str) -> Result<&str, String> {
    // Path::new(name).file_name() 取出路徑的最後一段。
    // 如果 name 本身就是純檔名，最後一段就等於整個 name；
    // 只要它帶了任何路徑（../、資料夾/、C:），最後一段就會跟 name 不一樣，或根本沒有（. 和 ..）。
    if Path::new(name).file_name() != Some(OsStr::new(name)) {
        return Err(format!("不是檔名：{name}"));
    }
    Ok(name)
}

/// 黑名單：列出危險的字元，有就拒絕
fn safe_name_blacklist(name: &str) -> Result<&str, String> {
    if name.contains('/') || name.contains('\\') || name.contains("..") {
        Err(format!("黑名單拒絕：{name}"))
    } else {
        Ok(name)
    }
}

fn main() {
    for name in ["cat.png", "../secret.txt", "photos/cat.png", r"..\secret.txt", ".", "", "C:secret.txt"] {
        println!("{name:?}");
        println!("  白名單：{:?}", safe_name(name));
        println!("  黑名單：{:?}", safe_name_blacklist(name));
    }

    println!();
    println!("黑名單漏掉的：");
    println!("  \".\" 和 \"\"：資料夾.join(\".\") 就是資料夾本身，不是資料夾裡的檔案。");
    println!("  \"C:secret.txt\"：在 Windows 上代表「C 槽目前資料夾裡的 secret.txt」，完全跳出圖片資料夾。");
    println!("黑名單要列出所有作業系統的所有怪招，永遠列不完；");
    println!("白名單只問一件事：「這是不是一個純檔名？」交給標準函式庫依照目前的作業系統判斷。");
}

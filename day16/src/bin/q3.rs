//! Day 16 題 3（挑戰）：is_some_and 和 map(...).unwrap_or(false) 有什麼差別？
//!
//! 執行你的練習：cargo run --bin q3
//! 參考解答：examples/q3.rs（cargo run --example q3）
//!
//! 下面的 is_picture 照抄 Yarncat main.rs 第 69–75 行（只是把大小上限改小，方便測試）。
//! 請寫 is_picture_without：做一樣的事，但不用 is_some_and、is_ok_and，
//! 改用 map(...).unwrap_or(false)（或 match），再比較哪一個好讀。
//! main 會在暫存資料夾建立幾個測試用的檔案和資料夾，並確認兩個版本的結果一樣。

// 還沒寫完時，有些參數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, dead_code)]

use std::path::Path;

const PICTURE_EXTS: [&str; 6] = ["png", "jpg", "jpeg", "gif", "webp", "bmp"];
const PICTURE_MAX_BYTES: u64 = 100; // Yarncat 是 20 MB，這裡改成 100 位元組方便測試

/// Yarncat 的寫法
fn is_picture(path: &Path) -> bool {
    let ext_ok = path
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| PICTURE_EXTS.contains(&e.to_ascii_lowercase().as_str()));
    ext_ok && std::fs::metadata(path).is_ok_and(|m| m.is_file() && m.len() <= PICTURE_MAX_BYTES)
}

/// 不用 is_some_and、is_ok_and 的寫法
fn is_picture_without(path: &Path) -> bool {
    todo!("題 3：改寫 is_picture")
}

fn main() -> std::io::Result<()> {
    let dir = std::env::temp_dir().join("yarncat_day16");
    std::fs::create_dir_all(dir.join("folder.png"))?; // 名字像圖片的「資料夾」
    std::fs::write(dir.join("cat.png"), "假裝是圖片")?;
    std::fs::write(dir.join("photo.JPG"), "假裝是圖片")?;
    std::fs::write(dir.join("notes.txt"), "不是圖片")?;
    std::fs::write(dir.join("huge.gif"), "x".repeat(200))?; // 超過 100 位元組

    for name in ["cat.png", "photo.JPG", "notes.txt", "huge.gif", "folder.png", "ghost.png"] {
        let p = dir.join(name);
        let a = is_picture(&p);
        let b = is_picture_without(&p);
        println!("{name:>10} → {a}");
        assert_eq!(a, b, "{name} 兩個版本的結果不一樣");
    }
    Ok(())
}

//! Day 16 題 3 參考解答
//!
//! 執行：cargo run --example q3

use std::path::Path;

const PICTURE_EXTS: [&str; 6] = ["png", "jpg", "jpeg", "gif", "webp", "bmp"];
const PICTURE_MAX_BYTES: u64 = 100; // Yarncat 是 20 MB，這裡改成 100 位元組方便測試

/// Yarncat 的寫法：is_some_and 一次問「有沒有值，而且符不符合條件」
fn is_picture(path: &Path) -> bool {
    let ext_ok = path
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| PICTURE_EXTS.contains(&e.to_ascii_lowercase().as_str()));
    ext_ok && std::fs::metadata(path).is_ok_and(|m| m.is_file() && m.len() <= PICTURE_MAX_BYTES)
}

/// 改寫一：map(...) 先算出 Option<bool>，再用 unwrap_or(false) 把「沒有值」當成 false
fn is_picture_without(path: &Path) -> bool {
    let ext_ok = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| PICTURE_EXTS.contains(&e.to_ascii_lowercase().as_str()))
        .unwrap_or(false);
    ext_ok
        && std::fs::metadata(path)
            .map(|m| m.is_file() && m.len() <= PICTURE_MAX_BYTES)
            .unwrap_or(false)
}

/// 改寫二：用 match，每一步都攤開來寫
fn is_picture_match(path: &Path) -> bool {
    let ext_ok = match path.extension().and_then(|e| e.to_str()) {
        Some(e) => PICTURE_EXTS.contains(&e.to_ascii_lowercase().as_str()),
        None => false,
    };
    if !ext_ok {
        return false;
    }
    match std::fs::metadata(path) {
        Ok(m) => m.is_file() && m.len() <= PICTURE_MAX_BYTES,
        Err(_) => false,
    }
}

fn main() -> std::io::Result<()> {
    let dir = std::env::temp_dir().join("yarncat_day16");
    std::fs::create_dir_all(dir.join("folder.png"))?;
    std::fs::write(dir.join("cat.png"), "假裝是圖片")?;
    std::fs::write(dir.join("photo.JPG"), "假裝是圖片")?;
    std::fs::write(dir.join("notes.txt"), "不是圖片")?;
    std::fs::write(dir.join("huge.gif"), "x".repeat(200))?;

    for name in ["cat.png", "photo.JPG", "notes.txt", "huge.gif", "folder.png", "ghost.png"] {
        let p = dir.join(name);
        let a = is_picture(&p);
        assert_eq!(a, is_picture_without(&p), "{name}");
        assert_eq!(a, is_picture_match(&p), "{name}");
        println!("{name:>10} → {a}");
    }

    println!();
    println!("is_some_and(f) 和 map(f).unwrap_or(false) 結果完全一樣：");
    println!("  有值：看 f 回答 true 還是 false；沒有值：false。");
    println!("差別在讀起來：is_some_and 一個名字就說完「有，而且符合」，");
    println!("map + unwrap_or 要讀到最後才知道「沒有值的時候算 false」。");
    Ok(())
}

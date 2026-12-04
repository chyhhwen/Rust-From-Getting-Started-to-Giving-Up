//! Day 27 題 1 參考解答
//!
//! 執行：cargo run --example q1

use std::path::Path;

/// 先寫暫存檔、再改名：任何時候去讀 path，讀到的不是完整的舊檔就是完整的新檔
fn save_atomic(path: &Path, text: &str) -> std::io::Result<()> {
    let tmp = path.with_extension("json.tmp"); // diary.json → diary.json.tmp（放在同一個資料夾）
    std::fs::write(&tmp, text)?; // 寫到一半當機：壞掉的是暫存檔，正本完全沒動到
    std::fs::rename(&tmp, path)?; // 同一個磁碟上的改名通常是一步完成的；已經有 path 就直接取代
    Ok(())
}

fn main() -> std::io::Result<()> {
    let dir = std::env::temp_dir().join("yarncat_day27");
    std::fs::create_dir_all(&dir)?; // 資料夾不存在就建立（已經存在也不會出錯）
    let path = dir.join("diary.json");

    save_atomic(&path, r#"{ "pets": 3 }"#)?;
    println!("第一次存檔：{}", std::fs::read_to_string(&path)?);
    save_atomic(&path, r#"{ "pets": 5 }"#)?;
    println!("第二次存檔：{}", std::fs::read_to_string(&path)?);
    println!("暫存檔還在嗎？{}", path.with_extension("json.tmp").exists());

    // 暫存檔一定要跟正本放在同一個資料夾（同一個磁碟）：
    // 跨磁碟的「改名」其實是複製再刪除，就不是一步完成了，甚至可能直接失敗。
    Ok(())
}

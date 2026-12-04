//! Day 21 題 1：一條鏈挑出圖片檔
//!
//! 執行你的練習：cargo run --bin q1
//! 參考解答：examples/q1.rs（cargo run --example q1）
//!
//! 從 files 裡留下圖片檔，規則：
//!   - 副檔名是 png、jpg、jpeg、gif（不分大小寫）
//!   - 不要以 . 開頭的隱藏檔
//! 用一條迭代器鏈完成：files.iter().filter(...).filter(...).collect()
//! 提示：is_picture_name 已經寫好了，可以直接在 filter 裡用。

// 還沒寫完時，有些變數、程式碼用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, unreachable_code, dead_code)]

const PICTURE_EXTS: [&str; 4] = ["png", "jpg", "jpeg", "gif"];

/// 名字的副檔名是不是圖片（不分大小寫）
fn is_picture_name(name: &str) -> bool {
    match name.rsplit_once('.') {
        Some((_, ext)) => PICTURE_EXTS.contains(&ext.to_ascii_lowercase().as_str()),
        None => false,
    }
}

fn main() {
    let files = vec!["a.png", "b.txt", ".c.jpg", "d.GIF"];
    let pictures: Vec<&str> = todo!("題 1：用一條鏈挑出圖片檔");
    println!("{pictures:?}");
}

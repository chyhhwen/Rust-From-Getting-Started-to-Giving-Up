//! Day 4 題 2：判斷副檔名在不在 PICTURE_EXTS 裡
//!
//! 執行你的練習：cargo run --bin q2
//! 參考解答：examples/q2.rs（cargo run --example q2）

// 還沒寫完時，有些參數、常數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, dead_code)]

/// 跟 Yarncat main.rs 第 59 行一模一樣：大泡泡用得了的圖片副檔名
const PICTURE_EXTS: [&str; 6] = ["png", "jpg", "jpeg", "gif", "webp", "bmp"];

/// 副檔名在不在清單裡？提示：陣列有 .contains(&值)
fn is_ext_ok(ext: &str) -> bool {
    todo!("題 2：判斷 ext 在不在 PICTURE_EXTS 裡")
}

fn main() {
    for ext in ["png", "gif", "txt", "PNG"] {
        println!("{ext:>4} → {}", is_ext_ok(ext));
    }
}

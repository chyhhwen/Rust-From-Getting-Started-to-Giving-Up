//! Day 4 題 2 參考解答
//!
//! 執行：cargo run --example q2

/// 跟 Yarncat main.rs 第 59 行一模一樣：大泡泡用得了的圖片副檔名
const PICTURE_EXTS: [&str; 6] = ["png", "jpg", "jpeg", "gif", "webp", "bmp"];

/// 副檔名在不在清單裡？
fn is_ext_ok(ext: &str) -> bool {
    // contains 要的是「元素的參照」。元素型別是 &str，所以要傳 &ext（型別是 &&str）。
    PICTURE_EXTS.contains(&ext)
}

/// 加碼：不分大小寫。Yarncat 的 is_picture 也是先轉小寫再比對（第 73 行）。
fn is_ext_ok_ignore_case(ext: &str) -> bool {
    PICTURE_EXTS.contains(&ext.to_ascii_lowercase().as_str())
}

fn main() {
    // {ext:>4} 表示「靠右對齊、佔 4 格」，讓輸出排整齊。
    for ext in ["png", "gif", "txt", "PNG"] {
        println!("{ext:>4} → {}", is_ext_ok(ext));
    }
    println!("不分大小寫：PNG → {}", is_ext_ok_ignore_case("PNG"));
    println!("清單裡有 {} 種副檔名，第一種是 {}", PICTURE_EXTS.len(), PICTURE_EXTS[0]);
}

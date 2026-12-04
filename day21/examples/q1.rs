//! Day 21 題 1 參考解答
//!
//! 執行：cargo run --example q1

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

    let pictures: Vec<&str> = files
        .iter() // 借用每個元素：拿到的是 &&str
        .filter(|name| is_picture_name(name)) // 只留圖片
        .filter(|name| !name.starts_with('.')) // 排除隱藏檔
        .copied() // &&str → &str（&str 是 Copy，直接複製出來）
        .collect(); // 收成 Vec<&str>：左邊標了型別，collect 才知道要收成什麼
    println!("{pictures:?}");

    // 跟手寫迴圈比一比：
    let mut by_hand = Vec::new();
    for name in &files {
        if is_picture_name(name) && !name.starts_with('.') {
            by_hand.push(*name);
        }
    }
    assert_eq!(pictures, by_hand);
    println!("手寫迴圈的結果一樣：{by_hand:?}");
}

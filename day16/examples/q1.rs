//! Day 16 題 1 參考解答
//!
//! 執行：cargo run --example q1

/// 用 match：每一種情況都寫出來
fn to_num_match(s: Option<&str>) -> u32 {
    match s {
        Some(text) => match text.parse::<u32>() {
            Ok(n) => n,
            Err(_) => 0,
        },
        None => 0,
    }
}

/// 用鏈：一站接一站
fn to_num_chain(s: Option<&str>) -> u32 {
    s.and_then(|text| text.parse::<u32>().ok()) // 有字串才解析；解析失敗也變成 None
        .unwrap_or(0) // 一路上任何一站是 None，最後就用 0
}

fn main() {
    for s in [Some("42"), Some("abc"), None] {
        println!("{s:?} → match：{}，鏈：{}", to_num_match(s), to_num_chain(s));
    }

    // 為什麼是 and_then 不是 map？因為 |text| text.parse().ok() 本身就回傳 Option。
    // 用 map 會得到 Option<Option<u32>>（盒子裡又裝了一個盒子）：
    let nested = Some("42").map(|text| text.parse::<u32>().ok());
    println!("用 map 會得到：{nested:?}");
}

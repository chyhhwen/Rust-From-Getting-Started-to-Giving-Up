//! Day 5 題 2 參考解答
//!
//! 執行：cargo run --example q2

/// 毛色名稱：不能是空字串、長度不超過 20、全部是小寫英文字母
fn valid_name(s: &str) -> bool {
    // 整個函式就是一個 bool 表達式，沒有分號，算出來的值就是回傳值。
    // && 是「而且」：前面不成立，後面就不用算了。
    // |c| c.is_ascii_lowercase() 是一個「小函式」（閉包，第 20 天會講）：
    // all 會把每個字元 c 交給它檢查，全部都回答 true，all 才是 true。
    !s.is_empty() && s.len() <= 20 && s.chars().all(|c| c.is_ascii_lowercase())
}

fn main() {
    // {name:?} 會把字串連引號一起印出來，空字串才看得出來是 ""。
    for name in ["gray", "orange", "", "Gray", "blue gray", "abcdefghijklmnopqrstu", "橘色"] {
        println!("{name:?} → {}", valid_name(name));
    }
}

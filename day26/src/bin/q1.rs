//! Day 26 題 1：替 valid_day 寫至少 5 個測試
//!
//! 執行你的測試：cargo test --bin q1
//! 參考解答：examples/q1.rs（cargo test --example q1）
//!
//! valid_day 已經寫好了（第 9 天的版本）。請在下面的 mod tests 裡寫測試，至少包含：
//!   正常的日期、用斜線的日期、空字串、11 個字元、全形數字。
//! 每個測試是一個加上 #[test] 的函式，用 assert!(條件) 或 assert_eq!(實際, 預期) 檢查。

fn valid_day(day: &str) -> bool {
    let b = day.as_bytes();
    b.len() == 10
        && b.iter().enumerate().all(|(i, c)| if i == 4 || i == 7 { *c == b'-' } else { c.is_ascii_digit() })
}

fn main() {
    println!("這一題要用 cargo test --bin q1 執行測試。");
    println!("2026-12-04 → {}", valid_day("2026-12-04"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_normal_day() {
        assert!(valid_day("2026-12-04"));
    }

    // 在下面加上更多測試：斜線、空字串、11 個字元、全形數字……
}

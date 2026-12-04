//! Day 26 題 3（挑戰）：valid_day("2026-13-45") 會回傳什麼？
//!
//! 執行你的測試：cargo test --bin q3
//! 參考解答：examples/q3.rs（cargo test --example q3）
//!
//! 1. 先猜：13 月 45 日，valid_day 會說它合法嗎？
//! 2. 寫一個測試 rejects_impossible_date，斷言 valid_day("2026-13-45") 應該是 false，執行看看。
//! 3. 決定要不要修 valid_day，並在註解裡寫下理由。
//!    提示：看 Yarncat 的 diary_add，日期拿來做什麼用？壞日期會造成什麼實際的問題嗎？

// 還沒寫完時，測試裡的 use 用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_imports)]

fn valid_day(day: &str) -> bool {
    let b = day.as_bytes();
    b.len() == 10
        && b.iter().enumerate().all(|(i, c)| if i == 4 || i == 7 { *c == b'-' } else { c.is_ascii_digit() })
}

fn main() {
    println!("這一題要用 cargo test --bin q3 執行測試。");
    println!("2026-13-45 → {}", valid_day("2026-13-45"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_impossible_date() {
        todo!("題 3：寫一個會揭露問題的測試")
    }
}

//! Day 5 題 2：毛色名稱的規則（Yarncat main.rs 第 519 行 set_coat 的規則）
//!
//! 執行你的練習：cargo run --bin q2
//! 參考解答：examples/q2.rs（cargo run --example q2）
//!
//! 規則：不能是空字串、長度不超過 20、全部是小寫英文字母。
//! 會用到：
//!   s.is_empty()                            是不是空字串
//!   s.len()                                 長度（位元組數；全是英文字母時就等於字數）
//!   s.chars().all(|c| c.is_ascii_lowercase())  每個字元是不是都是小寫英文字母

// 還沒寫完時，有些參數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, dead_code)]

fn valid_name(s: &str) -> bool {
    todo!("題 2：照規則回傳 true 或 false")
}

fn main() {
    for name in ["gray", "orange", "", "Gray", "blue gray", "abcdefghijklmnopqrstu", "橘色"] {
        println!("{name:?} → {}", valid_name(name));
    }
}

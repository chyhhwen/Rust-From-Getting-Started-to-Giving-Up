//! Day 5 題 3（挑戰）：把 valid_name 改成回傳 Result<(), String>
//!
//! 執行你的練習：cargo run --bin q3
//! 參考解答：examples/q3.rs（cargo run --example q3）
//!
//! Result 第 15 天才會正式介紹，今天先知道兩件事就好：
//!   成功：Ok(())                         () 表示「成功了，但沒有東西要交給你」
//!   失敗：Err(format!("毛色的名字不對：{s}"))  把錯誤訊息包在 Err 裡交回去

// 還沒寫完時，有些參數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, dead_code)]

fn check_name(s: &str) -> Result<(), String> {
    todo!("題 3：合格回傳 Ok(())，不合格回傳 Err(訊息)")
}

fn main() {
    for name in ["gray", "Gray", ""] {
        println!("{name:?} → {:?}", check_name(name));
    }
}

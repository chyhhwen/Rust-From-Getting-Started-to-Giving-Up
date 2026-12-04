//! Day 5 題 1：不用 return 寫出 area，再故意多加一個分號讀錯誤訊息
//!
//! 執行你的練習：cargo run --bin q1
//! 參考解答：examples/q1.rs（cargo run --example q1）

// 還沒寫完時，有些參數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, dead_code)]

/// 長方形面積。不要用 return：讓最後一行（不加分號）的值當回傳值。
fn area(w: u32, h: u32) -> u32 {
    todo!("題 1：回傳 w * h")
}

fn main() {
    println!("3 × 4 = {}", area(3, 4));
    println!("長條面積 = {}", area(1920, 150));

    // 寫完之後，故意在 area 最後一行的後面加上分號，執行一次，讀編譯器的錯誤說明，再拿掉分號。
}

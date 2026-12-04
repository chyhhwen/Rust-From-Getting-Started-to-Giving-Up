//! Day 9 題 1 參考解答
//!
//! 執行：cargo run --example q1

fn main() {
    let name = "毛球貓";
    println!("len()           = {}", name.len()); // 位元組數
    println!("chars().count() = {}", name.chars().count()); // 字數（Unicode 字元數）
    println!("位元組：{:x?}", name.as_bytes()); // {:x?} 用十六進位印出每個位元組

    // 一個字一個字拆開，看每個字佔幾個位元組。
    for c in name.chars() {
        println!("{c} 佔 {} 個位元組", c.len_utf8());
    }

    let en = "Mochi";
    println!("{en:?}：len() = {}，chars().count() = {}", en.len(), en.chars().count());

    // 解釋：Rust 的字串一律用 UTF-8 編碼。英文字母 1 個位元組，常用中文字 3 個位元組，
    // len() 算的是位元組，所以「毛球貓」是 9；chars().count() 一個字一個字數，才是 3。
}

//! Day 11 題 3（挑戰）：找貓的位置，找不到就回傳 None
//!
//! 執行你的練習：cargo run --bin q3
//! 參考解答：examples/q3.rs（cargo run --example q3）
//!
//! 寫 fn find_cat(names: &[&str], name: &str) -> Option<usize>：
//!   找到就回傳 Some(位置)，找不到回傳 None。
//! 在 main 裡分別處理「找到」和「找不到」兩種情況。
//! 提示：for i in 0..names.len() 走過每個位置；處理結果可以用 match：
//!   match find_cat(...) {
//!       Some(i) => ...,
//!       None => ...,
//!   }

// 還沒寫完時，有些參數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, dead_code)]

fn find_cat(names: &[&str], name: &str) -> Option<usize> {
    todo!("題 3：找到回傳 Some(位置)，找不到回傳 None")
}

fn main() {
    let names = ["毛球", "橘子", "黑糖"];
    for who in ["橘子", "小白"] {
        // 用 match 處理 find_cat(&names, who) 的結果：
        //   找到：印出「橘子 在第 2 個（索引 1）」
        //   找不到：印出「找不到 小白」
        todo!("題 3：處理找到和找不到兩種情況")
    }
}

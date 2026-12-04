//! Day 3 題 2：螢幕高 1080、縮放比例 1.25，長條實際有多高？頂端的 y 是多少？
//!
//! 執行你的練習：cargo run --bin q2
//! 參考解答：examples/q2.rs（cargo run --example q2）
//!
//! 函式的寫法第 5 天才會詳細講，今天先照著下面的格式填空就好：
//! `fn 名字(參數: 型別) -> 回傳型別 { ... }`，最後一行不加分號就是回傳值。

// 還沒寫完時，有些參數、常數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, dead_code)]

/// 長條的高度（邏輯像素），跟 Yarncat 一樣是 150
const STRIP_HEIGHT: f64 = 150.0;

/// 長條實際有幾個像素高：STRIP_HEIGHT × 縮放比例，四捨五入成 u32
fn strip_height(scale: f64) -> u32 {
    todo!("題 2：算出長條的實際高度")
}

/// 長條頂端的 y：長條貼著螢幕底部，所以是「螢幕底部 − 長條高度」
/// 提示：screen_bottom 是 i32、height 是 u32，相減前要先轉型
fn strip_top(screen_bottom: i32, height: u32) -> i32 {
    todo!("題 2：算出長條頂端的 y")
}

fn main() {
    let h = strip_height(1.25);
    let top = strip_top(1080, h);
    println!("長條高度：{h} 像素");
    println!("長條頂端：y = {top}");
}

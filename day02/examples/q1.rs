//! Day 2 題 1 參考解答
//!
//! 執行：cargo run --example q1
//!
//! 原本的寫法會得到：
//!   error[E0384]: cannot assign twice to immutable variable `count`
//! 意思是「不能對不可變的變數賦值第二次」。Rust 的變數預設不能改，要改就得在宣告時加 mut。

fn main() {
    let mut count = 0; // 加上 mut：告訴編譯器（和讀程式的人）這個值之後會變
    count += 1; // 等於 count = count + 1
    println!("count = {count}"); // {count} 會換成變數 count 的值

    // 對照：沒加 mut 的變數只能讀，不能改。
    let price = 35;
    println!("罐頭一個 {price} 元");
}

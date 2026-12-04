//! Day 5 題 1 參考解答
//!
//! 執行：cargo run --example q1

/// 長方形面積
fn area(w: u32, h: u32) -> u32 {
    w * h // 最後一行沒有分號：它的值就是整個函式的回傳值
}

// 如果寫成 `w * h;`（多一個分號），會得到：
//
//   error[E0308]: mismatched types
//    |
//    | fn area(w: u32, h: u32) -> u32 {
//    |    ----                    ^^^ expected `u32`, found `()`
//    |    |
//    |    implicitly returns `()` as its body has no tail or `return` expression
//    |     w * h;
//    |          - help: remove this semicolon to return this value
//
// 加了分號，w * h 就變成「算完就丟掉」的敘述，函式最後沒有值，只剩下 ()。
// 但函式簽名說好要回傳 u32，型別對不上，所以編譯失敗。

fn main() {
    println!("3 × 4 = {}", area(3, 4));
    println!("長條面積 = {}", area(1920, 150));
}

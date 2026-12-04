//! Day 4 題 3（挑戰）：用型別別名 Rect 寫 center，算出矩形的中心點
//!
//! 執行你的練習：cargo run --bin q3
//! 參考解答：examples/q3.rs（cargo run --example q3）

// 還沒寫完時，有些參數、常數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, dead_code)]

/// 跟 Yarncat main.rs 第 189 行一樣：(x, y, 寬, 高)
type Rect = (i32, i32, u32, u32);

/// 回傳矩形中心點 (x, y)。提示：中心 x = 左邊 x + 寬 / 2，記得先轉成 f64 再算
fn center(r: Rect) -> (f64, f64) {
    todo!("題 3：算出中心點")
}

fn main() {
    let status_window: Rect = (100, 200, 360, 500);
    println!("中心點：{:?}", center(status_window));
}

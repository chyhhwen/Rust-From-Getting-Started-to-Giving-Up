//! Day 4 題 3 參考解答
//!
//! 執行：cargo run --example q3

/// 跟 Yarncat main.rs 第 189 行一樣：(x, y, 寬, 高)
type Rect = (i32, i32, u32, u32);

/// 回傳矩形中心點 (x, y)
fn center(r: Rect) -> (f64, f64) {
    let (x, y, w, h) = r;
    // 先全部轉成 f64 再算：寬是奇數時（例如 361），中心會落在 .5 的位置，整數會算不準。
    (x as f64 + w as f64 / 2.0, y as f64 + h as f64 / 2.0)
}

fn main() {
    let status_window: Rect = (100, 200, 360, 500);
    println!("中心點：{:?}", center(status_window));

    // type 只是別名：Rect 和 (i32, i32, u32, u32) 是同一個型別，可以混著用。
    let plain: (i32, i32, u32, u32) = (0, 0, 361, 150);
    println!("寬是奇數時：{:?}", center(plain));
}

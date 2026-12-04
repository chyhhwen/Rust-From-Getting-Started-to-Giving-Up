//! Day 3 題 2 參考解答
//!
//! 執行：cargo run --example q2

/// 長條的高度（邏輯像素），跟 Yarncat 一樣是 150
const STRIP_HEIGHT: f64 = 150.0;

/// 長條實際有幾個像素高：STRIP_HEIGHT × 縮放比例，四捨五入成 u32
fn strip_height(scale: f64) -> u32 {
    // 150.0 * 1.25 = 187.5，round() 四捨五入成 188.0（還是 f64），再用 as 轉成 u32。
    // 如果不先 round()，as 會直接把小數點後面砍掉，得到 187。
    (STRIP_HEIGHT * scale).round() as u32
}

/// 長條頂端的 y：長條貼著螢幕底部，所以是「螢幕底部 − 長條高度」
fn strip_top(screen_bottom: i32, height: u32) -> i32 {
    // i32 和 u32 不能直接相減，要先把 height 轉成 i32。
    // y 用 i32 是因為螢幕座標可以是負的（主螢幕左邊或上面還有別的螢幕時）。
    screen_bottom - height as i32
}

fn main() {
    let h = strip_height(1.25);
    let top = strip_top(1080, h);
    println!("長條高度：{h} 像素");
    println!("長條頂端：y = {top}");

    // 對照：沒有先 round() 的話
    println!("沒有四捨五入：{} 像素", (STRIP_HEIGHT * 1.25) as u32);
}

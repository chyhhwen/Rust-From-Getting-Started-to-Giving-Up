//! Day 6 題 2 參考解答
//!
//! 執行：cargo run --example q2

/// 跟 Yarncat 一樣：每 60 格檢查一次位置（main.rs 第 44 行）
const PLACE_CHECK_TICKS: u32 = 60;

fn main() {
    let mut tick: u32 = 0;

    // loop 本身是表達式：break 後面帶的值，就是整個 loop 的值。
    let stopped_at = loop {
        tick += 1;
        if tick % PLACE_CHECK_TICKS == 0 {
            println!("第 {tick} 格：檢查位置");
        }
        if tick == 300 {
            break tick; // 離開 loop，並把 tick 當成 loop 的值交出去
        }
    };

    println!("迴圈結束，帶出來的值：{stopped_at}");
}

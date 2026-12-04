//! Day 3 題 1 參考解答
//!
//! 執行：cargo run --example q1

fn main() {
    let a: u8 = 255; // u8 的範圍是 0..=255，255 已經是最大值

    // 繞回：超過上限就從 0 重新開始，像只有兩位數的叫號機 99 → 00
    println!("wrapping_add(1)   = {}", a.wrapping_add(1));

    // 飽和：卡在上限，像裝滿就停的水杯
    println!("saturating_add(1) = {}", a.saturating_add(1));

    // 檢查：先問「會不會超過」，超過就回傳 None，沒超過才是 Some(結果)
    println!("checked_add(1)    = {:?}", a.checked_add(1));
    println!("checked_add(0)    = {:?}", a.checked_add(0));

    // 如果直接寫 a + 1：debug 版執行時會 panic「attempt to add with overflow」，
    // release 版則會默默繞回 0。行為不一致，所以想要哪一種就明確選一個方法。
}

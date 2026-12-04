//! Day 3 題 3（挑戰）：-1 轉成 u32 會變成什麼？為什麼 Yarncat 用 try_from 處理別人送來的 port？
//!
//! 執行你的練習：cargo run --bin q3
//! 參考解答：examples/q3.rs（cargo run --example q3）
//!
//! 對照 Yarncat 的 link.rs 第 605 行：
//!   port: v["port"].as_u64().and_then(|p| u16::try_from(p).ok()).filter(|&p| p > 0)?,

fn main() {
    // 1. 印出 -1i32 as u32 的結果。
    // 2. 假設別人送來的 port 是 70000（u64），分別印出 `70000u64 as u16` 和 `u16::try_from(70000u64)`。
    // 3. 用一兩句話（印出來或寫在註解）說明：為什麼 Yarncat 用 try_from 而不是 as？
    todo!("題 3：印出三個轉型結果並說明")
}

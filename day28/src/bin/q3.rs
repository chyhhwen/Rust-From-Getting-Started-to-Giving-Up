//! Day 28 題 3（挑戰）：讀懂 Yarncat 的 mod appkit
//!
//! 執行你的練習：cargo run --bin q3
//! 參考解答：examples/q3.rs（cargo run --example q3）
//!
//! 讀 Yarncat main.rs 第 326–404 行（cursor_in_strip 的 macOS 版和 mod appkit）的註解與程式碼，
//! 用自己的話回答三個問題，把下面三個「（請寫在這裡）」換成你的答案：
//!   1. 為什麼需要 unsafe？
//!   2. #[repr(C)] 防止了什麼問題？
//!   3. 這段程式的安全前提是什麼？（提示：看「只能在主執行緒呼叫」）
//! 參考解答另外附了兩個小實驗：#[repr(C)] 怎麼改變 struct 的大小，以及一個最小的 unsafe 範例。

fn main() {
    let why_unsafe = "（請寫在這裡）";
    let why_repr_c = "（請寫在這裡）";
    let safety = "（請寫在這裡）";

    println!("1. 為什麼需要 unsafe：{why_unsafe}");
    println!("2. #[repr(C)] 防止的問題：{why_repr_c}");
    println!("3. 安全前提：{safety}");
}

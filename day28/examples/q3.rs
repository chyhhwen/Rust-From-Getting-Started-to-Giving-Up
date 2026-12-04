//! Day 28 題 3 參考解答
//!
//! 執行：cargo run --example q3

use std::mem::size_of;

/// 沒有 #[repr(C)]：Rust 可以自由調整欄位順序，把空隙填掉
#[allow(dead_code)]
struct RustLayout {
    a: u8,
    b: u32,
    c: u8,
}

/// 有 #[repr(C)]：欄位照寫的順序排，跟 C 語言（以及 AppKit）的規則一樣
#[allow(dead_code)]
#[repr(C)]
struct CLayout {
    a: u8,
    b: u32,
    c: u8,
}

fn main() {
    println!("1. 為什麼需要 unsafe：");
    println!("   msg_send! 是直接呼叫 Objective-C 寫的 AppKit，參數和回傳值的型別、指標是否有效，");
    println!("   Rust 編譯器都看不到也檢查不了，所以這些呼叫必須包在 unsafe 裡，由寫程式的人保證正確。");
    println!("   會走這條路，是因為 tao 的 cursor_position 在多螢幕、縮放比例不同時會算錯（第 334–337 行的註解）。");
    println!("2. #[repr(C)] 防止的問題：");
    println!("   Rust 預設可以重新排列 struct 的欄位。AppKit 回傳的 CGPoint、CGRect 是照 C 的規則排的，");
    println!("   加上 #[repr(C)]，Rust 這邊的欄位順序和大小才會跟 AppKit 一模一樣，讀出來的 x、y 才不會錯位。");
    println!("3. 安全前提：");
    println!("   AppKit 的視窗只能在主執行緒操作，所以 cursor_in_window 只能在主執行緒呼叫（第 392 行的註解），");
    println!("   而且傳進去的 view 必須是有效的視窗內容 view。呼叫端用 run_on_main_thread 確保了這兩件事（第 343–347 行）。");

    // 小實驗一：#[repr(C)] 會改變記憶體排列
    println!();
    println!("小實驗：同樣三個欄位（u8、u32、u8）");
    println!("  Rust 預設排列：{} 個位元組（Rust 把兩個 u8 擺在一起，省掉空隙）", size_of::<RustLayout>());
    println!("  #[repr(C)]：  {} 個位元組（照順序排，u32 前後都要補空隙對齊）", size_of::<CLayout>());

    // 小實驗二：最小的 unsafe。解參照「裸指標」是編譯器無法保證安全的操作之一。
    let x = 42;
    let p: *const i32 = &x; // 建立裸指標是安全的
    // SAFETY: p 指向上一行的 x，x 在這裡還活著、而且沒有人在修改它，所以讀它是安全的。
    let y = unsafe { *p };
    println!("透過裸指標讀到：{y}");
    // unsafe 區塊只做這一件事，旁邊寫清楚「為什麼這裡是安全的」，這就是負責任的 unsafe。
}

//! Day 6 題 1 參考解答
//!
//! 執行：cargo run --example q1

fn main() {
    // 1..=100 包含 100；如果寫 1..100，就只跑到 99。
    for i in 1..=100 {
        // 15 的倍數一定也是 3 和 5 的倍數，所以要「先」檢查 15，
        // 不然它會先被 i % 3 == 0 那格接走，永遠輪不到「喵呼嚕」。
        if i % 15 == 0 {
            println!("喵呼嚕");
        } else if i % 3 == 0 {
            println!("喵");
        } else if i % 5 == 0 {
            println!("呼嚕");
        } else {
            println!("{i}");
        }
    }
}

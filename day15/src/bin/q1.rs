//! Day 15 題 1：解析 port，三種錯誤各有各的訊息
//!
//! 執行你的練習：cargo run --bin q1
//! 參考解答：examples/q1.rs（cargo run --example q1）
//!
//! 寫 fn parse_port(s: &str) -> Result<u16, String>：
//!   不是數字（包括負數、空字串） → Err("不是數字：「…」")
//!   是 0                         → Err("port 不能是 0")
//!   超過 65535                   → Err("port 太大：…")
//!   其他                         → Ok(port)
//! 提示：如果直接 s.parse::<u16>()，70000 和 "abc" 會得到同一種失敗，分不出「太大」還是「不是數字」。
//!       可以先解析成範圍比較大的 u64，再自己檢查範圍。

// 還沒寫完時，有些參數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, dead_code)]

fn parse_port(s: &str) -> Result<u16, String> {
    todo!("題 1：解析 port")
}

fn main() {
    for s in ["52525", "abc", "0", "70000", "-1", ""] {
        println!("{s:?} → {:?}", parse_port(s));
    }
}

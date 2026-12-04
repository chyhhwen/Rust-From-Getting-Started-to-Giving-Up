//! Day 26 題 2：重現 Yarncat 的 link::tests::lines
//!
//! 執行你的測試：cargo test --bin q2
//! 參考解答：examples/q2.rs（cargo test --example q2）
//!
//! 下面的 read_line 一字不改地取自 Yarncat 的 link.rs 第 619–631 行（PolyForm Noncommercial 1.0.0）。
//! 在 Yarncat 裡跑這個測試要先編譯整個 Tauri（見 README）；這裡把它單獨拿出來，幾秒鐘就能跑。
//! 請在 mod tests 裡寫一個 lines 測試，檢查：
//!   1. "hi\r\n" 讀出 "hi"（Windows 的 \r\n 也要處理）
//!   2. "\n" 讀出 ""（空行，Yarncat 拿它當心跳）
//!   3. "{\"t\":1}\n" 讀出 "{\"t\":1}"
//!   4. 一行超過 MAX_LINE 就回傳 None
//!   5. 沒有換行就斷線，也回傳 None

// 還沒寫完時，測試裡的 use 用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_imports)]

use std::io::{BufRead, Read};

const MAX_LINE: usize = 4096;

/// 讀一行（不含換行）。斷線、逾時、超過 MAX_LINE、不是 UTF-8 都是 None
fn read_line(r: &mut impl BufRead) -> Option<String> {
    let mut buf = Vec::new();
    let n = r.by_ref().take(MAX_LINE as u64 + 1).read_until(b'\n', &mut buf).ok()?;
    if n == 0 || buf.last() != Some(&b'\n') {
        return None;
    }
    buf.pop();
    if buf.last() == Some(&b'\r') {
        buf.pop();
    }
    String::from_utf8(buf).ok()
}

fn main() {
    let mut r = std::io::BufReader::new("哈囉\n".as_bytes());
    println!("這一題要用 cargo test --bin q2 執行測試。read_line 讀到：{:?}", read_line(&mut r));
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::BufReader;

    #[test]
    fn lines() {
        todo!("題 2：照 README 的五點寫出測試")
    }
}

//! Day 26 題 2 參考解答
//!
//! 執行測試：cargo test --example q2
//!
//! read_line 和 lines 測試都取自 Yarncat 的 link.rs（第 619–631、684–695 行，PolyForm Noncommercial 1.0.0）。

use std::io::{BufRead, Read};

const MAX_LINE: usize = 4096;

/// 讀一行（不含換行）。斷線、逾時、超過 MAX_LINE、不是 UTF-8 都是 None
fn read_line(r: &mut impl BufRead) -> Option<String> {
    let mut buf = Vec::new();
    // take(MAX_LINE + 1)：最多只讀 4097 個位元組，對方送一行無限長的資料也吃不光記憶體
    let n = r.by_ref().take(MAX_LINE as u64 + 1).read_until(b'\n', &mut buf).ok()?;
    if n == 0 || buf.last() != Some(&b'\n') {
        return None; // 沒讀到東西（斷線），或讀滿了還沒看到換行（太長）
    }
    buf.pop(); // 拿掉 \n
    if buf.last() == Some(&b'\r') {
        buf.pop(); // Windows 的換行是 \r\n，也拿掉 \r
    }
    String::from_utf8(buf).ok()
}

fn main() {
    let mut r = std::io::BufReader::new("哈囉\n".as_bytes());
    println!("這一題要用 cargo test --example q2 執行測試。read_line 讀到：{:?}", read_line(&mut r));
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::BufReader;

    /// 跟 Yarncat link.rs 第 685–695 行一模一樣
    #[test]
    fn lines() {
        let long = "x".repeat(MAX_LINE + 1);
        // {{ 和 }} 是 format! 裡的大括號本身
        let data = format!("hi\r\n\n{{\"t\":1}}\n{long}\n");
        // 第 17 天的泛型：read_line 只要求「會一行一行讀」，所以可以直接讀記憶體裡的字串，不用開網路
        let mut r = BufReader::new(data.as_bytes());
        assert_eq!(read_line(&mut r).as_deref(), Some("hi"));
        assert_eq!(read_line(&mut r).as_deref(), Some(""));
        assert_eq!(read_line(&mut r).as_deref(), Some("{\"t\":1}"));
        assert_eq!(read_line(&mut r), None); // 一行太長
        let mut r = BufReader::new("沒有換行就斷了".as_bytes());
        assert_eq!(read_line(&mut r), None);
    }
}

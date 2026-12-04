//! Day 27 題 3（挑戰）：一行超過 100 個位元組就斷線
//!
//! 執行你的練習：cargo run --bin q3
//! 參考解答：examples/q3.rs（cargo run --example q3）
//! 測試：伺服器開著的時候，在第二個終端機執行 cargo run --bin client -- --demo（最後一行是 200 個位元組）
//!
//! 把題 2 的 echo 伺服器改成：每行最多 100 個位元組（不含換行），超過就斷線。
//! 做法參考 Yarncat 的 read_line（link.rs 第 620–631 行）：
//!   r.by_ref().take(MAX_LINE as u64 + 1).read_until(b'\n', &mut buf)
//! 最多只讀 MAX_LINE + 1 個位元組；讀滿了還沒看到換行，就代表這行太長。
//! 為什麼不先 lines() 整行讀進來再檢查長度？想一想對方送一行 10 GB 的資料會怎樣。

// 還沒寫完時，有些參數、匯入、常數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, unused_imports, dead_code)]

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;

const MAX_LINE: usize = 100;

/// 讀一行（不含換行）；斷線、太長、不是 UTF-8 都回傳 None
fn read_limited_line(r: &mut impl BufRead) -> Option<String> {
    todo!("題 3：最多讀 MAX_LINE + 1 個位元組")
}

fn main() -> std::io::Result<()> {
    todo!("題 3：用 read_limited_line 改寫 echo 伺服器")
}

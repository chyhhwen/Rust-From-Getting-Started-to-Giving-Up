//! Day 27 題 2：寫一個 echo 伺服器
//!
//! 執行你的練習：cargo run --bin q2
//! 參考解答：examples/q2.rs（cargo run --example q2）
//! 測試：伺服器開著的時候，在第二個終端機執行 cargo run --bin client（或加上 -- --demo）
//!
//! 1. let listener = TcpListener::bind("127.0.0.1:7878")?;
//! 2. for stream in listener.incoming() { ... } 每來一個連線就處理一個
//!    （想同時服務好幾個人，就替每個連線開一個執行緒）
//! 3. 每個連線：用 BufReader 一行一行讀（.lines()），每讀到一行，就用 write_all 把同一行加上 \n 寫回去。

// 還沒寫完時，有些匯入用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_imports)]

use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;

fn main() -> std::io::Result<()> {
    todo!("題 2：寫出 echo 伺服器")
}

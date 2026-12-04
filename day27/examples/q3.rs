//! Day 27 題 3 參考解答
//!
//! 執行：cargo run --example q3（按 Ctrl+C 結束）
//! 測試：在第二個終端機執行 cargo run --bin client -- --demo

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;

const MAX_LINE: usize = 100;

/// 讀一行（不含換行）；斷線、太長、不是 UTF-8 都回傳 None。照抄 Yarncat 的 read_line，只改了上限。
fn read_limited_line(r: &mut impl BufRead) -> Option<String> {
    let mut buf = Vec::new();
    // take：最多只讀 MAX_LINE + 1 個位元組。對方送一行 10 GB 的資料，我們也只會讀進 101 個位元組。
    // 如果用 lines() 先把整行讀進來再檢查長度，那 10 GB 早就塞進記憶體了。
    let n = r.by_ref().take(MAX_LINE as u64 + 1).read_until(b'\n', &mut buf).ok()?;
    if n == 0 || buf.last() != Some(&b'\n') {
        return None; // n == 0：對方斷線；最後不是換行：讀滿上限了還沒看到換行，太長
    }
    buf.pop();
    if buf.last() == Some(&b'\r') {
        buf.pop();
    }
    String::from_utf8(buf).ok()
}

fn handle(stream: TcpStream) -> std::io::Result<()> {
    let peer = stream.peer_addr()?;
    println!("有人連進來：{peer}");
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut writer = stream;
    while let Some(line) = read_limited_line(&mut reader) {
        println!("收到：{line}");
        writer.write_all(line.as_bytes())?;
        writer.write_all(b"\n")?;
    }
    // 走到這裡：對方斷線，或送了太長／不合法的一行。函式結束時 writer 被丟掉，連線就關閉了。
    println!("{peer} 的連線結束（斷線或一行超過 {MAX_LINE} 個位元組）");
    Ok(())
}

fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:7878")?;
    println!("有長度上限的 echo 伺服器開在 127.0.0.1:7878（每行最多 {MAX_LINE} 個位元組），按 Ctrl+C 結束");
    for stream in listener.incoming() {
        let stream = stream?;
        thread::spawn(move || {
            if let Err(e) = handle(stream) {
                println!("連線出錯：{e}");
            }
        });
    }
    Ok(())
}

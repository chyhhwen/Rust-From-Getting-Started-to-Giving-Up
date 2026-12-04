//! Day 27 題 2 參考解答
//!
//! 執行：cargo run --example q2（按 Ctrl+C 結束）
//! 測試：在第二個終端機執行 cargo run --bin client

use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;

/// 服務一個連線：讀一行、回一行，直到對方斷線
fn handle(stream: TcpStream) -> std::io::Result<()> {
    let peer = stream.peer_addr()?;
    println!("有人連進來：{peer}");
    let reader = BufReader::new(stream.try_clone()?); // try_clone：同一條連線，一份讀、一份寫
    let mut writer = stream;
    for line in reader.lines() {
        let line = line?; // 讀失敗（例如對方送了不是 UTF-8 的資料）就結束這個連線
        println!("收到：{line}");
        writer.write_all(line.as_bytes())?;
        writer.write_all(b"\n")?;
    }
    println!("{peer} 離開了");
    Ok(())
}

fn main() -> std::io::Result<()> {
    // 127.0.0.1 只接受這台電腦自己的連線；寫 0.0.0.0 才會讓區網的其他電腦也連得進來
    let listener = TcpListener::bind("127.0.0.1:7878")?;
    println!("echo 伺服器開在 127.0.0.1:7878，按 Ctrl+C 結束");
    for stream in listener.incoming() {
        let stream = stream?;
        // 每個連線一個執行緒：一個人慢慢打字，不會擋住其他人
        thread::spawn(move || {
            if let Err(e) = handle(stream) {
                println!("連線出錯：{e}");
            }
        });
    }
    Ok(())
}

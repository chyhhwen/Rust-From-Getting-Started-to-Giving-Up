//! Day 27 的測試工具：連到 127.0.0.1:7878 的 echo 伺服器（不是題目，不用改）
//!
//! 先在一個終端機開伺服器：cargo run --bin q2（或 cargo run --example q2）
//! 再開第二個終端機：
//!   cargo run --bin client             自己打字：每按一次 Enter 送出一行，印出伺服器回的那一行
//!   cargo run --bin client -- --demo   自動送幾行測試，最後送一行 200 個位元組的長資料（題 3 用）
//! Windows 沒有內建 nc，所以用這支小程式代替。

use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;

fn main() -> std::io::Result<()> {
    let stream = TcpStream::connect("127.0.0.1:7878")?;
    let mut reader = BufReader::new(stream.try_clone()?); // 一份拿來讀
    let mut writer = stream; // 一份拿來寫

    let demo = std::env::args().any(|a| a == "--demo");
    let lines: Vec<String> = if demo {
        vec![String::from("哈囉"), String::from("毛球想吃罐頭"), "x".repeat(200)]
    } else {
        println!("已連上 127.0.0.1:7878，輸入文字後按 Enter 送出（Ctrl+C 結束）");
        Vec::new()
    };

    // 太長的行只顯示長度，畫面才不會被一整排 x 塞滿
    let show = |s: &str| if s.len() > 40 { format!("（{} 個位元組的長資料）", s.len()) } else { s.to_string() };

    let mut send_and_print = |line: &str| -> std::io::Result<bool> {
        writer.write_all(line.as_bytes())?;
        writer.write_all(b"\n")?; // 一行一則：結尾一定要有換行，對方才知道這一行結束了
        let mut reply = String::new();
        match reader.read_line(&mut reply) {
            Ok(n) if n > 0 => {
                println!("送出：{} → 伺服器回：{}", show(line), show(reply.trim_end()));
                Ok(true)
            }
            // 讀到 0 個位元組，或連線被重設（Windows 上常見）：都表示伺服器把連線關掉了
            _ => {
                println!("送出：{} → 伺服器把連線關掉了", show(line));
                Ok(false)
            }
        }
    };

    if demo {
        for line in &lines {
            if !send_and_print(line)? {
                break;
            }
        }
    } else {
        for line in std::io::stdin().lines() {
            if !send_and_print(&line?)? {
                break;
            }
        }
    }
    Ok(())
}

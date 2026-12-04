//! Day 25 題 1 參考解答
//!
//! 執行：cargo run --example q1

use std::sync::mpsc;
use std::thread;
use std::time::Duration;

fn main() {
    let (tx, rx) = mpsc::channel(); // tx：投單口（Sender），rx：收單的櫃員（Receiver）

    for cat in 1..=3 {
        let tx = tx.clone(); // 每個執行緒一個自己的 Sender，大家投進同一個口
        thread::spawn(move || {
            for m in 1..=5 {
                // send 會把 String 的所有權交出去：送出後，這個執行緒就碰不到它了
                tx.send(format!("貓 {cat} 喵了第 {m} 聲")).unwrap();
                thread::sleep(Duration::from_millis(10)); // 喵完休息一下，三隻貓的訊息就會交錯
            }
        }); // 執行緒結束時，它的 tx 被丟掉
    }
    drop(tx); // 主執行緒自己不送，把原本的 tx 丟掉；不然下面的 for 永遠等不到結束

    let mut count = 0;
    for msg in rx {
        // 每次迴圈就是一次 recv()：有訊息就拿，沒有就等；所有 Sender 都消失、而且訊息拿完了，迴圈才結束
        println!("{msg}");
        count += 1;
    }
    println!("一共收到 {count} 則");
}

//! Day 23 題 2 參考解答
//!
//! 執行：cargo run --example q2
//! 想親眼看到卡住：cargo run --example q2 -- --deadlock （按 Ctrl+C 結束）

use std::sync::Mutex;

fn main() {
    let m = Mutex::new(0u32);

    if std::env::args().any(|a| a == "--deadlock") {
        let g = m.lock().unwrap();
        println!("拿到第一把鑰匙：{}，接著要第二把……", *g);
        let g2 = m.lock().unwrap(); // 永遠等不到：鎖在 g 手上，而 g 要等這一行之後才會被丟掉
        println!("這行永遠不會印出來：{}", *g2);
        return;
    }

    // 不卡住的觀察方式：try_lock 不會等，拿不到鎖就立刻回傳 Err。
    let g = m.lock().unwrap();
    println!("拿著第一把鑰匙時，再試一次 try_lock：{}", if m.try_lock().is_err() { "拿不到" } else { "拿到了" });

    // 修法：在第二次 lock 之前，先把第一把鑰匙丟掉（或讓它離開大括號）。
    drop(g);
    let g2 = m.lock().unwrap();
    println!("drop 之後再 lock：拿到了，值是 {}", *g2);

    println!();
    println!("原因：lock() 會一直等，直到鎖被打開。第一把鑰匙 g 還在同一個執行緒手上，");
    println!("要等到 g 被丟掉鎖才會打開；但程式卡在第二次 lock()，永遠走不到丟掉 g 的那一行。");
    println!("自己等自己，這就是死結（deadlock）。");
    println!("（標準函式庫只保證第二次 lock 不會成功：實際上可能卡住，也可能 panic，不要依賴哪一種。）");
}

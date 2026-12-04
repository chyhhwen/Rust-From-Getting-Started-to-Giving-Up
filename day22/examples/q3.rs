//! Day 22 題 3 參考解答
//!
//! 執行：cargo run --example q3
//!
//! 用 Rc 會得到：
//!   error[E0277]: `Rc<String>` cannot be sent between threads safely
//!   help: ... the trait `Send` is not implemented for `Rc<String>`
//!
//! Send 的意思是「這個值可以安全地交給另一個執行緒」。
//! Rc 的計數用的是普通的加減法：兩個執行緒同時 clone 或 drop，可能同時讀到 2、各自加一寫回 3，
//! 少算一次，之後就可能提早釋放、或永遠不釋放。所以編譯器不准 Rc 跨執行緒。
//! Arc（Atomically Reference Counted）用「原子操作」加減計數，同時加也不會算錯，代價是稍微慢一點點。

use std::sync::Arc;
use std::thread;

fn main() {
    let name = Arc::new(String::from("毛球"));

    let mut handles = Vec::new();
    for i in 1..=3 {
        let mine = Arc::clone(&name); // 每個執行緒拿一份 Arc（計數 +1），不是複製字串
        handles.push(thread::spawn(move || {
            // 執行緒之間的執行順序不固定，所以這一行印出的先後、計數都可能每次不同
            println!("執行緒 {i} 看到：{mine}（目前共有 {} 份 Arc）", Arc::strong_count(&mine));
        }));
    }
    for h in handles {
        h.join().unwrap();
    }

    // 所有執行緒都結束了，它們手上的 Arc 也都被丟掉，只剩 main 這一份。
    println!("全部結束後，計數回到 {}", Arc::strong_count(&name));
}

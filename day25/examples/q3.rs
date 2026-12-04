//! Day 25 題 3 參考解答
//!
//! 執行：cargo run --example q3

use std::sync::mpsc;
use std::thread;

/// 跟 Yarncat link.rs 第 60–67 行一樣的形狀：連線層要告訴外面的事
enum Event {
    Msg(String), // 隔壁送來一則訊息
    Conn,        // 連上了、斷了
    Changed,     // 清單有變，狀態視窗要重畫
}

/// 模擬 Link::new：連線層只認得「一個收 Event 的回呼函式」，不知道外面怎麼處理。
/// 回呼要存起來、在別的執行緒被呼叫，所以是 Fn + Send + 'static（第 19、24 天）。
fn start_fake_link(sink: impl Fn(Event) + Send + 'static) -> thread::JoinHandle<()> {
    thread::spawn(move || {
        sink(Event::Changed);
        sink(Event::Conn);
        sink(Event::Msg(String::from("喵")));
        sink(Event::Msg(String::from("呼嚕")));
        sink(Event::Changed);
        sink(Event::Conn);
    })
}

fn main() {
    let (tx, rx) = mpsc::channel();

    // 跟 Yarncat 的測試（link.rs 第 711–719 行）一樣：把回呼接到 channel。
    // 事件可能在任何執行緒產生，經過 channel 全部送到主執行緒，在一個地方依序處理。
    // （Yarncat 用 Mutex::new(tx) 包了一層；Rust 1.72 之後 Sender 本身就能跨執行緒共用，可以省略。）
    let link = start_fake_link(move |e| {
        let _ = tx.send(e);
    });

    for e in rx {
        match e {
            Event::Msg(text) => println!("隔壁的貓說：{text}"),
            Event::Conn => println!("連線狀態變了"),
            Event::Changed => println!("清單有變，重畫狀態視窗"),
        }
    }
    // 迴圈結束：背景執行緒跑完，回呼（連同裡面的 tx）被丟掉，channel 就關了。
    link.join().unwrap();
    println!("連線層結束");
}

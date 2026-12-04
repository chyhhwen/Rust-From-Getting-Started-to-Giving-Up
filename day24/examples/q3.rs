//! Day 24 題 3 參考解答
//!
//! 執行：cargo run --example q3

use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

/// 「請馬上整理」：主執行緒設成 true，背景執行緒看到就整理並清掉
static REFRESH_NOW: AtomicBool = AtomicBool::new(false);
/// 「收工」
static STOP: AtomicBool = AtomicBool::new(false);

/// 每格 50 毫秒，每 20 格（約 1 秒）自己整理一次
const TICK: Duration = Duration::from_millis(50);
const CHECK_TICKS: u32 = 20;

fn main() {
    println!("每按一次 Enter 就馬上整理一次；輸入 q 再按 Enter 結束。");
    let start = Instant::now();

    let worker = thread::spawn(move || {
        let mut tick: u32 = 0;
        while !STOP.load(Ordering::Relaxed) {
            thread::sleep(TICK);
            tick = tick.wrapping_add(1);
            // swap(false)：讀出目前的值，同時設成 false。
            // 如果分成 load 再 store 兩步，中間剛好又有人設成 true，那一次請求就被我們清掉、漏掉了。
            let now = REFRESH_NOW.swap(false, Ordering::Relaxed);
            if now || tick % CHECK_TICKS == 0 {
                let why = if now { "你按了 Enter" } else { "定期" };
                println!("[{:>5.1} 秒] 整理一次（{why}）", start.elapsed().as_secs_f64());
            }
        }
    });

    for line in std::io::stdin().lines() {
        let Ok(line) = line else { break };
        if line.trim() == "q" {
            break;
        }
        REFRESH_NOW.store(true, Ordering::Relaxed); // 按下 Enter：請背景執行緒馬上整理
    }
    // 輸入 q，或輸入結束（例如按 Ctrl+Z／Ctrl+D、或輸入是從檔案導進來的）都會走到這裡
    STOP.store(true, Ordering::Relaxed);
    worker.join().unwrap();
    println!("收工");
}

//! Day 2 題 3 參考解答
//!
//! 執行：cargo run --example q3

/// 一分鐘最多摸幾次
const MAX_PETS_PER_MINUTE: u32 = 60;

/// 一天有幾秒。常數可以寫成算式，編譯器會在編譯時就先算好，執行時不用再算。
const DAY_SECONDS: u32 = 24 * 60 * 60;

/// 常數也可以用其他常數算出來。
const MAX_PETS_PER_DAY: u32 = DAY_SECONDS / 60 * MAX_PETS_PER_MINUTE;

fn main() {
    println!("一天有 {DAY_SECONDS} 秒，也就是 {} 分鐘", DAY_SECONDS / 60);
    println!("一分鐘最多摸 {MAX_PETS_PER_MINUTE} 次");
    println!("一天最多能摸 {MAX_PETS_PER_DAY} 次貓");
}

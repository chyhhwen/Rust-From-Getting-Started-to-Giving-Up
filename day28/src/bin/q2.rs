//! Day 28 題 2：依作業系統回傳不同的設定資料夾
//!
//! 執行你的練習：cargo run --bin q2
//! 參考解答：examples/q2.rs（cargo run --example q2）
//!
//! 寫兩個同名的函式 config_dir_name() -> &'static str：
//!   #[cfg(target_os = "windows")]        回傳 r"%APPDATA%\com.yarncat.desktop"
//!   #[cfg(not(target_os = "windows"))]   回傳 "~/.config/com.yarncat.desktop"
//! 編譯時只會留下其中一個，所以兩個同名也不會衝突。
//! （r"..." 是 raw string，裡面的反斜線就是反斜線，不用寫成兩個。）

fn main() {
    // println!("設定資料夾：{}", config_dir_name());
    todo!("題 2：寫出兩個依平台編譯的 config_dir_name")
}

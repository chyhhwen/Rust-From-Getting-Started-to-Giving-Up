//! Day 28 題 2 參考解答
//!
//! 執行：cargo run --example q2

/// Windows 版：只有替 Windows 編譯時才存在
#[cfg(target_os = "windows")]
fn config_dir_name() -> &'static str {
    r"%APPDATA%\com.yarncat.desktop"
}

/// 其他平台版：不是 Windows 時才存在
#[cfg(not(target_os = "windows"))]
fn config_dir_name() -> &'static str {
    "~/.config/com.yarncat.desktop"
}

fn main() {
    println!("設定資料夾：{}", config_dir_name());

    // cfg!(...) 是巨集版：編譯時就變成 true 或 false，可以放在一般的 if 裡。
    // 差別：#[cfg] 會讓整段程式碼「消失」（另一個平台的程式碼根本不會被編譯），
    // cfg! 只是一個常數，兩個分支都必須能在目前的平台上編譯。
    let os = if cfg!(target_os = "windows") {
        "Windows"
    } else if cfg!(target_os = "macos") {
        "macOS"
    } else {
        "其他（Linux……）"
    };
    println!("這個執行檔是替 {os} 編譯的");

    // debug_assertions：cargo build（debug 版）時是 true，cargo build --release 時是 false。
    // Yarncat 的 main.rs 第 2 行就是用它決定「正式版不要跳出主控台視窗」。
    println!("這是 debug 版嗎？{}", cfg!(debug_assertions));
}

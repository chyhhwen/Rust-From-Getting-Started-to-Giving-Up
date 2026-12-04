//! Day 1 題 3 參考解答
//!
//! 執行：cargo run --example q3

fn main() {
    println!("答案：objc2");
    println!("依據：它不在一般的 [dependencies]，而是寫在 [target.'cfg(target_os = \"macos\")'.dependencies] 底下，");
    println!("      意思是「目標作業系統是 macOS 時才需要的套件」，Windows 和 Linux 編譯時會直接略過它。");

    // 加碼：cfg!(...) 可以在程式裡問「現在是替哪個作業系統編譯」（第 28 天會詳細介紹）。
    // 字串裡的 \" 是「字串裡面的雙引號」，前面的反斜線告訴 Rust 這個引號不是字串的結尾。
    if cfg!(target_os = "macos") {
        println!("你現在用的是 macOS：編譯 Yarncat 時會用到 objc2。");
    } else {
        println!("你現在用的不是 macOS：編譯 Yarncat 時不會下載也不會編譯 objc2。");
    }
}

//! Day 16 題 2 參考解答
//!
//! 執行：cargo run --example q2

use std::path::Path;

fn ext_lower(path: &str) -> Option<String> {
    Path::new(path)
        .extension() // Option<&OsStr>：沒有副檔名就是 None
        .and_then(|e| e.to_str()) // to_str() 本身回傳 Option，所以用 and_then
        .map(|e| e.to_ascii_lowercase()) // to_ascii_lowercase() 一定成功，所以用 map
}

fn main() {
    for p in ["cat.PNG", "README", "archive.tar.gz", ".hidden", "dir/photo.JpEg"] {
        println!("{p} → {:?}", ext_lower(p));
    }
    // .hidden 沒有副檔名：以點開頭的檔名，整個名字都算主檔名。
    // archive.tar.gz 的副檔名只有最後一段 gz。
}

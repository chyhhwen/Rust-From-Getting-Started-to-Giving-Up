//! Day 16 題 2：用組合子取出小寫的副檔名
//!
//! 執行你的練習：cargo run --bin q2
//! 參考解答：examples/q2.rs（cargo run --example q2）
//!
//! 寫 fn ext_lower(path: &str) -> Option<String>：
//!   Path::new(path).extension()   取出副檔名，型別是 Option<&OsStr>（作業系統的字串，不一定是 UTF-8）
//!   .and_then(|e| e.to_str())     轉成 &str；不是合法的 UTF-8 就變成 None
//!   .map(|e| e.to_ascii_lowercase()) 轉成小寫的 String
//! 想一想：哪一站要用 and_then、哪一站要用 map？為什麼？

// 還沒寫完時，有些參數、匯入用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, unused_imports, dead_code)]

use std::path::Path;

fn ext_lower(path: &str) -> Option<String> {
    todo!("題 2：取出小寫的副檔名")
}

fn main() {
    for p in ["cat.PNG", "README", "archive.tar.gz", ".hidden", "dir/photo.JpEg"] {
        println!("{p} → {:?}", ext_lower(p));
    }
}

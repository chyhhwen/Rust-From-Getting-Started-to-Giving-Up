//! Day 17 題 3（挑戰）：count_lines 同時吃檔案和字串
//!
//! 執行你的練習：cargo run --bin q3
//! 參考解答：examples/q3.rs（cargo run --example q3）
//!
//! 寫 fn count_lines(r: impl BufRead) -> usize，算出有幾行。
//! 提示：BufRead 有 .lines() 方法，會一行一行讀；.count() 數有幾個（第 21 天的迭代器）。
//! main 已經寫好：一次傳檔案（BufReader<File>），一次傳字串（"a\nb\nc".as_bytes()）。
//! 同一個函式，不用改一個字，兩種來源都能用，這就是 Yarncat 的 read_line 能直接拿字串測試的原因。

// 還沒寫完時，有些參數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, dead_code)]

use std::fs::File;
use std::io::{BufRead, BufReader};

fn count_lines(r: impl BufRead) -> usize {
    todo!("題 3：數出有幾行")
}

fn main() -> std::io::Result<()> {
    let path = std::env::temp_dir().join("yarncat_day17.txt");
    std::fs::write(&path, "毛球\n橘子\n黑糖\n小白\n")?;

    let file = BufReader::new(File::open(&path)?);
    println!("檔案有 {} 行", count_lines(file));

    let text = "a\nb\nc";
    println!("字串有 {} 行", count_lines(text.as_bytes()));
    Ok(())
}

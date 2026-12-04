//! Day 17 題 3 參考解答
//!
//! 執行：cargo run --example q3

use std::fs::File;
use std::io::{BufRead, BufReader};

/// 參數寫 impl BufRead：任何「會一行一行讀」的東西都可以傳進來。
/// 等於 fn count_lines<R: BufRead>(r: R) -> usize 的簡寫。
fn count_lines(r: impl BufRead) -> usize {
    r.lines().count()
}

fn main() -> std::io::Result<()> {
    let path = std::env::temp_dir().join("yarncat_day17.txt");
    std::fs::write(&path, "毛球\n橘子\n黑糖\n小白\n")?;

    // 來源一：檔案。File 本身不會一行一行讀，包一層 BufReader 才會（也比較快）。
    let file = BufReader::new(File::open(&path)?);
    println!("檔案有 {} 行", count_lines(file));

    // 來源二：記憶體裡的字串。&[u8] 本身就實作了 BufRead。
    let text = "a\nb\nc";
    println!("字串有 {} 行", count_lines(text.as_bytes()));

    // 編譯器其實產生了兩個版本：count_lines::<BufReader<File>> 和 count_lines::<&[u8]>，
    // 各自最佳化，執行時沒有「判斷是哪一種來源」的成本。
    Ok(())
}

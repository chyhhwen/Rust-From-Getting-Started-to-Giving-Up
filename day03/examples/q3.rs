//! Day 3 題 3 參考解答
//!
//! 執行：cargo run --example q3

fn main() {
    // as 只是把同一串位元「換個方式解讀」，不檢查範圍。
    // -1 的 i32 位元是 32 個 1，當成 u32 解讀就是 u32 的最大值。
    let x: i32 = -1;
    println!("-1i32 as u32 = {}", x as u32);

    // 70000 超過 u16 的上限 65535。as 會直接砍掉高位元：70000 - 65536 = 4464。
    // 程式不會報錯，只是默默拿到一個錯的 port。
    let p: u64 = 70000;
    println!("70000u64 as u16 = {}", p as u16);

    // try_from 會檢查範圍：放得下才是 Ok(值)，放不下就是 Err。
    println!("u16::try_from(70000u64) = {:?}", u16::try_from(p));
    println!("u16::try_from(52525u64) = {:?}", u16::try_from(52525u64));

    // Yarncat 的寫法：.ok() 把 Result 換成 Option（第 16 天會講），不合法的 port 就變成 None，
    // 整則廣播直接被丟掉，而不是拿一個錯的 port 去連線。
    println!();
    println!("說明：port 是別人從網路送來的，可能是任何數字。");
    println!("用 as 的話，70000 會悄悄變成 4464，程式就會去連一個錯的 port；");
    println!("用 try_from 的話，超出範圍會得到錯誤，可以直接拒絕這則訊息。");
}

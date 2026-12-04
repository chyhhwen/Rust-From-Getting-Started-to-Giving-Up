//! Day 20 題 1 參考解答
//!
//! 執行：cargo run --example q1

fn main() {
    let mut count = 0;

    // 這個閉包會「修改」它捕捉到的 count，所以它是 FnMut。
    // 呼叫 FnMut 會改變閉包自己的狀態，所以 inc 這個變數本身也要是 mut。
    let mut inc = || count += 1;
    inc();
    inc();
    inc();
    // inc 最後一次被使用是上一行，它對 count 的可變借用到這裡結束，下面才能讀 count。
    println!("count = {count}");

    // 拿掉 let mut inc 的 mut 會得到：
    //   error[E0596]: cannot borrow `inc` as mutable, as it is not declared as mutable
    //   note: calling `inc` requires mutable binding due to mutable borrow of `count`

    // 對照：只讀取的閉包是 Fn，呼叫它不會改變任何東西，變數不用 mut。
    let name = "毛球";
    let greet = || println!("哈囉，{name}");
    greet();
    greet();
}

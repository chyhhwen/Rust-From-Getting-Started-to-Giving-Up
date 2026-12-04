//! Day 7 題 3 參考解答
//!
//! 執行：cargo run --example q3

use std::thread;

fn main() {
    let names = vec![
        String::from("毛球"),
        String::from("橘子"),
        String::from("黑糖"),
    ];

    // move：把 names 的所有權整個搬進閉包，跟著新執行緒走。
    // 新執行緒可能比 main 裡這段程式活得更久，如果只是借用，
    // 就有可能用到已經被釋放的清單，所以 Rust 要求你明確把它交出去。
    let handle = thread::spawn(move || {
        let count = names.len();
        for n in names {
            // for 把清單裡的名字一個一個「拿出來」，清單本身在這裡被用掉了
            println!("執行緒裡：{n}");
        }
        count // 執行緒也可以回傳值，join() 會把它帶回來
    });

    // names 已經被搬進執行緒了，這裡不能再用：
    // println!("{names:?}"); // ← error[E0382]: borrow of moved value: `names`

    let count = handle.join().unwrap(); // 等執行緒跑完，拿回它的回傳值
    println!("主執行緒：新執行緒印完了 {count} 隻貓");

    // 拿掉 move 會得到：
    //   error[E0373]: closure may outlive the current function, but it borrows `names`,
    //                 which is owned by the current function
    //   help: to force the closure to take ownership of `names` ..., use the `move` keyword
}

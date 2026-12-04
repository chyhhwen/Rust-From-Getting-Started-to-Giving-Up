//! Day 8 題 3 參考解答
//!
//! 執行：cargo run --example q3
//!
//! 原本的程式會得到：
//!   error[E0502]: cannot borrow `v` as mutable because it is also borrowed as immutable
//!   first 借了 v（共享借用），還沒用完；push 又要可變地借用 v，兩者衝突。

fn main() {
    // 為什麼要擋？看 push 前後的容量（capacity）就知道。
    let mut v = vec![String::from("毛球")];
    println!("push 前：長度 {}，容量 {}", v.len(), v.capacity());
    v.push(String::from("橘子"));
    println!("push 後：長度 {}，容量 {}", v.len(), v.capacity());
    // 原本只預留 1 格，放不下第 2 個，Vec 只好向電腦要一塊更大的記憶體，
    // 把舊資料搬過去，再把舊的那塊還回去。如果 first 還指著舊的那塊，
    // 它就指到已經被還回去的記憶體了。Rust 在編譯時就擋住這種情況。

    // 修法一：調整順序，先用完參照再修改。
    let mut v = vec![String::from("毛球")];
    let first = &v[0];
    println!("修法一：第一隻是 {first}"); // first 最後一次被使用，借用到這裡就結束
    v.push(String::from("橘子")); // 現在沒有人借著 v 了，可以改
    println!("修法一：清單是 {v:?}");

    // 修法二：複製一份，first 擁有自己的字串，跟 v 再也沒關係。
    let mut v = vec![String::from("毛球")];
    let first = v[0].clone();
    v.push(String::from("橘子"));
    println!("修法二：第一隻是 {first}，清單是 {v:?}");
}

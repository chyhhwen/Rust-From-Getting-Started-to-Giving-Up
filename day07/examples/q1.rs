//! Day 7 題 1 參考解答
//!
//! 執行：cargo run --example q1
//!
//! 原本的程式會得到：
//!   error[E0382]: borrow of moved value: `a`
//! 意思是：a 的值已經被移動（move）給 b 了，a 不再擁有任何東西，所以不能再用。

fn main() {
    // 方法一：clone，花一點成本做一份完整的複製品，a 和 b 各自擁有一份。
    let a = String::from("毛球");
    let b = a.clone();
    println!("方法一（clone）：a = {a}，b = {b}");

    // 方法二：借用，b 只是一個指向 a 的參照（明天的主題），a 還是主人。
    let a = String::from("毛球");
    let b = &a;
    println!("方法二（借用）：a = {a}，b = {b}");

    // 對照：整數是 Copy 型別，賦值時直接複製，不會移動，所以兩個都能用。
    let x = 5;
    let y = x;
    println!("整數不會被移走：x = {x}，y = {y}");
}

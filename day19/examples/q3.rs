//! Day 19 題 3 參考解答
//!
//! 執行：cargo run --example q3

/// 存起來的閉包可能在任何時候被呼叫（甚至在別的執行緒），所以要求 'static：
/// 閉包裡不能有「借來的、可能先消失的」東西。
fn store<F: Fn() + 'static>(f: F) -> Box<dyn Fn()> {
    Box::new(f)
}

fn make_callbacks() -> Vec<Box<dyn Fn()>> {
    let name = String::from("毛球");
    // 不加 move 的話，閉包只是借用 name；但 name 在 make_callbacks 結束時就會被釋放，
    // 存起來的閉包之後才被呼叫，就會用到已經不在的 name。錯誤訊息：
    //   error[E0373]: closure may outlive the current function, but it borrows `name`
    //   note: function requires argument type to outlive `'static`
    let meow = store(move || println!("{name} 喵了一聲"));

    // 字串字面值本身就是 &'static str（寫死在程式裡，一直都在），借用它沒問題，不用 move。
    let poster: &'static str = "毛球，歡迎回家！";
    let welcome = store(move || println!("{poster}"));

    vec![meow, welcome]
}

fn main() {
    let callbacks = make_callbacks(); // make_callbacks 已經結束，裡面的區域變數都不在了
    for f in &callbacks {
        f(); // 但閉包帶著自己擁有的資料，照樣能用
    }
}

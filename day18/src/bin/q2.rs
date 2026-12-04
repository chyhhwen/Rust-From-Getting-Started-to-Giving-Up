//! Day 18 題 2：自己定義 trait Toy，有一個預設方法
//!
//! 執行你的練習：cargo run --bin q2
//! 參考解答：examples/q2.rs（cargo run --example q2）
//!
//! trait Toy 已經定義好了：name 每個玩具都要自己寫，follows_everywhere 有預設的 false。
//! 請為 Yarn 和 Laser 實作 Toy，只有 Laser 覆寫 follows_everywhere（回傳 true）。

// 還沒寫完時，有些型別、函式用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, dead_code)]

trait Toy {
    fn name(&self) -> String;

    /// 會不會跟著游標跑遍全螢幕。預設不會。
    fn follows_everywhere(&self) -> bool {
        false
    }
}

struct Yarn;
struct Laser;

// 在這裡寫 impl Toy for Yarn { ... } 和 impl Toy for Laser { ... }

/// 任何實作了 Toy 的型別都可以傳進來
fn report(t: &impl Toy) {
    let range = if t.follows_everywhere() { "跑遍全螢幕" } else { "只在長條裡" };
    println!("{}：{range}", t.name());
}

fn main() {
    todo!("題 2：實作 Toy 之後，呼叫 report(&Yarn) 和 report(&Laser)")
}

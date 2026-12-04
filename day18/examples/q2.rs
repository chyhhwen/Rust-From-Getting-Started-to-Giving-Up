//! Day 18 題 2 參考解答
//!
//! 執行：cargo run --example q2

trait Toy {
    fn name(&self) -> String;

    /// 會不會跟著游標跑遍全螢幕。預設不會。
    fn follows_everywhere(&self) -> bool {
        false
    }
}

struct Yarn;
struct Laser;

impl Toy for Yarn {
    fn name(&self) -> String {
        String::from("毛線球")
    }
    // 沒寫 follows_everywhere：直接用 trait 的預設版本（false）
}

impl Toy for Laser {
    fn name(&self) -> String {
        String::from("雷射光")
    }

    fn follows_everywhere(&self) -> bool {
        true // 覆寫預設方法
    }
}

/// 任何實作了 Toy 的型別都可以傳進來（第 17 天的 impl Trait）
fn report(t: &impl Toy) {
    let range = if t.follows_everywhere() { "跑遍全螢幕" } else { "只在長條裡" };
    println!("{}：{range}", t.name());
}

fn main() {
    report(&Yarn);
    report(&Laser);
}

//! Day 20 題 3（挑戰）：仿照 update_settings，用 FnOnce 決定「改什麼」
//!
//! 執行你的練習：cargo run --bin q3
//! 參考解答：examples/q3.rs（cargo run --example q3）
//!
//! 寫 fn update<T: Clone>(state: &mut T, change: impl FnOnce(&mut T)) -> T：
//!   呼叫 change 修改 state，再回傳修改後的一份快照（clone）。
//! 再用它寫 set_coat 和 set_furniture，每個函式只要一兩行。
//! 想一想：set_coat 的閉包為什麼是 FnOnce？

// 還沒寫完時，有些參數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, dead_code)]

use std::collections::BTreeMap;

#[derive(Debug, Clone, Default)]
struct Settings {
    coat: Option<String>,
    furniture: BTreeMap<String, bool>,
}

fn update<T: Clone>(state: &mut T, change: impl FnOnce(&mut T)) -> T {
    todo!("題 3：呼叫 change，再回傳快照")
}

fn set_coat(state: &mut Settings, coat: String) -> Settings {
    todo!("題 3：用 update 設定毛色")
}

fn set_furniture(state: &mut Settings, name: &str, on: bool) -> Settings {
    todo!("題 3：用 update 設定家具")
}

fn main() {
    let mut settings = Settings::default();
    println!("一開始：{settings:?}");
    println!("換毛色：{:?}", set_coat(&mut settings, String::from("orange")));
    println!("收起貓跳台：{:?}", set_furniture(&mut settings, "tree", false));
    println!("擺出紙箱：{:?}", set_furniture(&mut settings, "box", true));
}

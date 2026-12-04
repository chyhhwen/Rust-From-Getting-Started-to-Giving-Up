//! Day 20 題 3 參考解答
//!
//! 執行：cargo run --example q3

use std::collections::BTreeMap;

#[derive(Debug, Clone, Default)]
struct Settings {
    coat: Option<String>,
    furniture: BTreeMap<String, bool>,
}

/// 固定的流程寫在這裡（Yarncat 還會在這裡上鎖、存檔、通知視窗），
/// 「改什麼」交給呼叫的人用閉包決定。
fn update<T: Clone>(state: &mut T, change: impl FnOnce(&mut T)) -> T {
    change(state);
    state.clone()
}

fn set_coat(state: &mut Settings, coat: String) -> Settings {
    // 閉包把 coat「搬進」設定：Some(coat) 拿走了 coat 的所有權，
    // 搬一次就沒了，不能再呼叫第二次，所以這個閉包只實作 FnOnce。
    update(state, |s| s.coat = Some(coat))
}

fn set_furniture(state: &mut Settings, name: &str, on: bool) -> Settings {
    // 閉包的內容可以是一個區塊。insert 會回傳舊的值，這裡用不到，所以結尾加分號丟掉它。
    update(state, |s| {
        s.furniture.insert(name.to_string(), on);
    })
}

fn main() {
    let mut settings = Settings::default();
    println!("一開始：{settings:?}");
    println!("換毛色：{:?}", set_coat(&mut settings, String::from("orange")));
    println!("收起貓跳台：{:?}", set_furniture(&mut settings, "tree", false));
    println!("擺出紙箱：{:?}", set_furniture(&mut settings, "box", true));
}

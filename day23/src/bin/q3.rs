//! Day 23 題 3（挑戰）：鎖裡只做最少的事，存檔和通知都在鎖外面
//!
//! 執行你的練習：cargo run --bin q3
//! 參考解答：examples/q3.rs（cargo run --example q3）
//!
//! Store 用 Mutex 保護 Settings。請完成 update：
//!   1. 上鎖，呼叫 change 修改設定，複製一份快照，然後「放掉鎖」（用一個 { } 區塊）。
//!   2. 在鎖外面印出「已存檔：…」，再呼叫 self.coat() 印出「通知視窗：…」。
//! 想一想：如果第 2 步放在鎖還沒放掉的時候做，會發生什麼事？（提示：coat() 自己也要拿同一把鎖）

// 還沒寫完時，有些參數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, dead_code)]

use std::sync::Mutex;

#[derive(Debug, Clone)]
struct Settings {
    coat: String,
}

struct Store {
    settings: Mutex<Settings>,
}

impl Store {
    /// 讀目前的毛色（會拿一次鎖）
    fn coat(&self) -> String {
        self.settings.lock().unwrap().coat.clone()
    }

    fn update(&self, change: impl FnOnce(&mut Settings)) {
        todo!("題 3：鎖裡修改並複製快照，鎖外存檔和通知")
    }
}

fn main() {
    let store = Store { settings: Mutex::new(Settings { coat: String::from("gray") }) };
    store.update(|s| s.coat = String::from("orange"));
    store.update(|s| s.coat.push_str("（虎斑）"));
}

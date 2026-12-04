//! Day 10 題 3（挑戰）：照抄 Yarncat 的 Placer，模擬「系統連續三次不肯配合」
//!
//! 執行你的練習：cargo run --bin q3
//! 參考解答：examples/q3.rs（cargo run --example q3）
//!
//! 對照 Yarncat main.rs 第 247–273 行。差別只在：
//!   - 用自己的 FakeWindow 取代真正的視窗（已經寫好了）。
//!   - want 由參數傳進來（Yarncat 是用 strip_rect 算出來的）。
//!   - check 回傳一段文字說明這次做了什麼，方便印出來看。

// 還沒寫完時，有些參數、欄位用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, dead_code)]

/// (x, y, 寬, 高)
type Rect = (i32, i32, u32, u32);

/// 同一個目標位置最多補擺幾次
const PLACE_RETRIES: u8 = 3;

/// 假的視窗：stubborn 是 true 時，系統「不肯配合」，叫它搬它也不動。
struct FakeWindow {
    pos: Rect,
    stubborn: bool,
    moves: u32, // 被叫去搬了幾次
}

impl FakeWindow {
    fn actual_rect(&self) -> Rect {
        self.pos
    }

    fn apply_rect(&mut self, r: Rect) {
        self.moves += 1;
        if !self.stubborn {
            self.pos = r;
        }
    }
}

/// 擺放員：記住「該擺在哪」和「同一個位置已經補擺幾次」。
/// Option 明天才會講：None 表示「還不知道」，Some(r) 表示「有一個位置 r」。
struct Placer {
    want: Option<Rect>,
    retries: u8,
}

impl Placer {
    /// 規則（跟 Yarncat 一樣）：
    ///   1. 實際位置已經等於 want：記下 want、retries 歸 0，回傳 "位置正確"。
    ///   2. 跟上次的目標一樣：如果已經補擺 PLACE_RETRIES 次，就回傳 "放棄：已經補擺 3 次，先不搬了"；
    ///      否則 retries 加 1。
    ///   3. 目標換了：記下新的 want，retries 設成 1。
    ///   4. 叫視窗搬過去（win.apply_rect(want)），回傳 format!("補擺（第 {} 次）", self.retries)。
    fn check(&mut self, win: &mut FakeWindow, want: Rect) -> String {
        todo!("題 3：照規則寫出 check")
    }
}

fn main() {
    let mut win = FakeWindow { pos: (0, 0, 800, 600), stubborn: true, moves: 0 };
    let mut placer = Placer { want: None, retries: 0 };

    let want = (0, 930, 1920, 150);
    for sec in 1..=5 {
        println!("第 {sec} 秒：{}", placer.check(&mut win, want));
    }
    println!("系統不配合的這 5 秒，一共搬了 {} 次", win.moves);

    // 系統恢復正常，使用者也換了螢幕（目標位置變了）
    win.stubborn = false;
    let want = (1920, 930, 2560, 150);
    for sec in 6..=8 {
        println!("第 {sec} 秒：{}", placer.check(&mut win, want));
    }
    println!("最後位置：{:?}，總共搬了 {} 次", win.actual_rect(), win.moves);
}

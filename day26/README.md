# Day 26｜測試

[← Day 25](../day25/README.md)｜[課程總覽](<../30 天學會 Rust（以 Yarncat 為教材）.md>)｜[Day 27 →](../day27/README.md)

> 第四週：並行、測試與真實世界　·　預計 1 小時

## 今天的目標

- 用 `#[test]` 和 `assert!` 系列寫單元測試，用 `cargo test` 執行。
- 知道 `#[cfg(test)] mod tests { use super::*; }` 這個慣例在做什麼。
- 學會寫「好測的程式」：把純邏輯和碰外部世界的程式分開。

## 生活小故事：麵包店的第一爐

小明家樓下有間麵包店，老闆每天開店前都會先試吃第一爐：吐司鬆不鬆、可頌有沒有層次、菠蘿的酥皮甜不甜。確定味道沒走樣，才把「營業中」的牌子掛出去。

有一次老闆換了新牌子的奶油。他沒有憑感覺說「應該差不多吧」，而是照著一張固定的試吃清單從頭試一遍，每一項都過關，才敢用新奶油。後來他還請了一位學徒，每次改配方，學徒就自動把整張清單試吃一輪，把結果寫在白板上：「通過 12 項，失敗 0 項」。

老闆特別在意「邊邊角角」：烤盤角落的那顆最容易烤焦，第一顆和最後一顆最容易出問題，所以清單上一定有它們。

他還有一個好習慣：配方寫在食譜本上，烤箱溫度另外控制。試配方的甜度和鹹度不需要真的開烤箱，用一小塊麵團就能檢查；要開烤箱的完整測試，一週做一次就好。

| 故事裡 | Rust 裡 |
| --- | --- |
| 開店前試吃第一爐 | 執行測試 |
| 固定的試吃清單 | 一個個 `#[test]` 函式 |
| 改配方就自動試吃一輪 | `cargo test` |
| 白板上的「通過 12 項，失敗 0 項」 | `test result: ok. 12 passed; 0 failed` |
| 烤盤角落最容易出問題 | 邊界情況：空字串、最大值、剛好多一格 |
| 不開烤箱也能試配方 | 把純邏輯和碰外部世界（檔案、網路）的程式分開 |

## 原理

### 1. 第一個測試

```rust
fn area(w: u32, h: u32) -> u32 {
    w * h
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn area_works() {
        assert_eq!(area(3, 4), 12);
    }
}
```

- 在函式上面加 `#[test]`，它就是一個測試。`cargo test` 會找出所有測試並執行。
- 測試裡用 `assert!` 檢查：條件不成立就 panic，這個測試就算失敗。
- `#[cfg(test)]`：這個模組只有在 `cargo test` 時才編譯，正式的執行檔裡不會有它。
- `use super::*;`：`tests` 是子模組，把父模組的所有東西帶進來，**包括私有函式**（第 13 天：子模組看得到父模組的私有項目）。

### 2. 三種 `assert`

```rust
assert!(valid_day("2026-12-04"));                  // 條件要是 true
assert_eq!(area(3, 4), 12);                        // 兩邊要相等
assert_ne!(new_id(), new_id());                    // 兩邊要不相等
assert!(!valid_day(""), "空字串不該通過");           // 最後可以加說明，失敗時會印出來
```

`assert_eq!` 失敗時會把兩邊的值都印出來，比 `assert!(a == b)` 好查得多，比較值的時候優先用它。

### 3. 執行測試

```text
cargo test                      # 執行全部測試
cargo test valid                # 只執行名字裡有 valid 的測試
cargo test -- --ignored         # 執行被 #[ignore] 標記的測試
```

全部通過時：

```text
running 7 tests
test tests::accepts_normal_day ... ok
test tests::rejects_empty ... ok
……
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

> 這個 repo 的每一題都是獨立的執行檔，所以要指定是哪一題：`cargo test --bin q1` 跑你的練習、`cargo test --example q1` 跑參考解答。

### 4. 其他好用的標記

```rust
#[test]
#[should_panic(expected = "除以零")]     // 預期會 panic，而且訊息要包含「除以零」
fn divide_by_zero_panics() { /* …… */ }

#[test]
#[ignore = "要連網路，平常不跑"]           // 平常略過，cargo test -- --ignored 才跑
fn slow_network_test() { /* …… */ }

#[test]
fn can_use_question_mark() -> Result<(), String> {   // 測試也可以回傳 Result，就能用 ?
    let n: u32 = "42".parse().map_err(|e: std::num::ParseIntError| e.to_string())?;
    assert_eq!(n, 42);
    Ok(())
}
```

### 5. 寫出好測的程式

測試最怕「要先準備一堆外部環境」：開視窗、連網路、找到某個檔案。祕訣是把程式分成兩層：

- **純邏輯**：只收參數、只回傳結果，不碰檔案、網路、時間。例如 `valid_day`、`parse_beacon`、`summary`。這種函式最好測，一個 `assert_eq!` 就搞定。
- **碰外部世界的外殼**：讀檔、寫檔、送網路，然後呼叫純邏輯。外殼越薄越好。

第 17 天的泛型也是一招：函式只要求 `impl BufRead`，測試時就能傳記憶體裡的字串，不用真的開網路。

### 6. 好測試的幾個習慣

- 一個測試只檢查一件事，名字直接說明它在檢查什麼（`rejects_empty` 比 `test3` 好）。
- 一定要測邊界：空的、剛好等於上限、剛好超過上限、奇怪的字元。
- 先讓測試失敗一次，確定它真的會抓到錯，再修程式讓它通過。

## 對照 Yarncat

`link.rs` 第 669–807 行有五個測試：`ids`、`lines`、`beacons`、`two_nodes`、`rejects`。看 `beacons`（第 697–708 行）：

```rust
#[test]
fn beacons() {
    let ok = br#"{"app":"yarncat","v":1,"id":"abcd1234","name":"A\u0007B","want":"","port":52525}"#;
    let b = parse_beacon(ok).expect("格式對");
    assert_eq!((b.id.as_str(), b.name.as_str(), b.port, b.re), ("abcd1234", "AB", 52525, false));
    assert!(parse_beacon(br#"{"app":"yarncat","v":2,"id":"abcd1234","port":1}"#).is_none());
    assert!(parse_beacon(br#"{"app":"yarncat","v":1,"id":"../x","port":1}"#).is_none());
    assert!(parse_beacon(br#"{"app":"yarncat","v":1,"id":"abcd1234","port":70000}"#).is_none());
    assert!(parse_beacon(b"not json").is_none());
    // ……
}
```

`parse_beacon` 處理「另一台電腦從網路送來的廣播」，是最需要防備的地方。測試一一確認：

- 控制字元會被清掉（`A\u0007B` 變成 `AB`，第 9 天的 `clean_name`）。
- 版本不對（`v: 2`）、代號帶 `../`、port 超過 65535（第 3 天的 `try_from`）、根本不是 JSON，全都被拒絕。

`br#"..."#` 是「raw 位元組字串」：裡面的雙引號不用跳脫，而且型別是 `&[u8]`，剛好就是網路收到的資料型別。

`two_nodes`（第 742 行起）更厲害：在同一台電腦上開兩個節點，錯開 port，從找到對方、互相勾選、連上、互傳訊息，一路測到一邊關掉另一邊會知道。這也解釋了為什麼 `Link::new` 要讓 port 可以設定：正式版兩個 port 都是 52525，測試時才能在同一台電腦上開兩個而不打架。**為了好測試而調整設計**，是寫測試帶來的另一個好處。

## 常見錯誤

### 測試模組忘了 `use super::*`

```text
error[E0425]: cannot find function `valid_day` in this scope
  --> src/main.rs:13:17
   |
13 |         assert!(valid_day("2026-12-04"));
   |                 ^^^^^^^^^ not found in this scope
   |
help: consider importing this function
   |
11 +     use crate::valid_day;
   |
```

`tests` 是另一個模組，看不到外面的名字，要先 `use super::*;`。

### 測試失敗時長這樣

```text
running 1 test
test tests::area_works ... FAILED

failures:

---- tests::area_works stdout ----

thread 'tests::area_works' (17060) panicked at src\main.rs:13:9:
assertion `left == right` failed
  left: 7
 right: 12

failures:
    tests::area_works

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

`left` 是 `assert_eq!` 第一個參數（實際算出來的 7），`right` 是第二個參數（預期的 12）。`area` 把乘法寫成加法了。

## 題目

| 題目 | 你的練習 | 參考解答 |
| --- | --- | --- |
| 題 1 | `cargo test --bin q1` | `cargo test --example q1` |
| 題 2 | `cargo test --bin q2` | `cargo test --example q2` |
| 題 3（挑戰） | `cargo test --bin q3` | `cargo test --example q3` |

今天的題目都用 `cargo test` 執行，不是 `cargo run`。

### 題 1：替 `valid_day` 寫測試

為第 9 天的 `valid_day` 寫至少 5 個測試案例，包含邊界情況（空字串、11 個字、全形數字）。

參考解答的輸出：

```text
running 7 tests
test tests::accepts_normal_day ... ok
test tests::dash_must_be_in_the_right_place ... ok
test tests::rejects_empty ... ok
test tests::rejects_full_width_digits ... ok
test tests::rejects_letters_and_spaces ... ok
test tests::rejects_slashes ... ok
test tests::rejects_wrong_length ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

### 題 2：Yarncat 的 `lines` 測試

原題是：在 Yarncat 的 `src-tauri` 目錄執行 `cargo test link::tests::lines`，讀懂輸出。第一次會下載並編譯整個 Tauri（兩百多個套件），需要網路，也要等好幾分鐘（Windows 還需要第 1 天提到的 Visual Studio C++ Build Tools）。最後幾行會是：

```text
running 1 test
test link::tests::lines ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 4 filtered out; finished in 0.00s
```

`link::tests::lines` 是測試的完整路徑：`link` 模組裡的 `tests` 模組裡的 `lines` 函式。`4 filtered out` 表示 `link.rs` 另外 4 個測試因為名字不符合而沒有執行。

不想等的話，練習檔把 `link.rs` 的 `read_line` 一字不改地搬了出來，請你照著下面五點，自己寫出 `lines` 測試，再跟 Yarncat 的版本比較：

1. `"hi\r\n"` 讀出 `"hi"`（Windows 的 `\r\n` 也要處理）。
2. `"\n"` 讀出 `""`（空行，Yarncat 拿它當心跳）。
3. `"{\"t\":1}\n"` 讀出 `{"t":1}`。
4. 一行超過 `MAX_LINE` 就回傳 `None`。
5. 沒有換行就斷線，也回傳 `None`。

提示：`BufReader::new(資料.as_bytes())` 可以把字串當成「會一行一行讀」的來源；`.as_deref()` 把 `Option<String>` 變成 `Option<&str>`，才能跟 `Some("hi")` 比較。

參考解答的輸出：

```text
running 1 test
test tests::lines ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

### 題 3（挑戰）：13 月 45 日

`valid_day("2026-13-45")` 會回傳什麼？寫一個會失敗的測試揭露它，再決定要不要修、為什麼。（提示：看這個函式真正要防的是什麼。）

參考解答把「會失敗的測試」標成 `#[ignore]`，另外寫了一個比較嚴格的 `valid_date` 做對照。`cargo test --example q3` 的輸出：

```text
running 3 tests
test tests::rejects_impossible_date ... ignored, valid_day 只檢查格式，這個測試會失敗；留著記錄這個已知的行為
test tests::valid_date_checks_the_calendar ... ok
test tests::valid_day_only_checks_format ... ok

test result: ok. 2 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

執行 `cargo test --example q3 -- --ignored` 就會看到它失敗。要不要修的判斷，寫在參考解答最後的註解裡。

## 小結

- `#[test]` 標記測試，`assert!`、`assert_eq!`、`assert_ne!` 檢查結果，`cargo test` 執行全部。
- `#[cfg(test)] mod tests { use super::*; }` 讓測試只在測試時編譯，而且能測私有函式。
- 把純邏輯和碰外部世界的程式分開，純邏輯就能用一行 `assert_eq!` 測完。
- 一定要測邊界情況；檢查要跟著「壞資料會造成什麼實際問題」走，不是越嚴格越好。

## 延伸閱讀

- 《Rust 程式設計語言》[第 11 章 編寫自動化測試](https://rust-lang.tw/book-tw/ch11-00-testing.html)
- [Rust by Example：Testing](https://doc.rust-lang.org/rust-by-example/testing.html)

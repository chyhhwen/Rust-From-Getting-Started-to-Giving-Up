# Day 16｜Option／Result 的組合子

[← Day 15](../day15/README.md)｜[課程總覽](<../30 天學會 Rust（以 Yarncat 為教材）.md>)｜[Day 17 →](../day17/README.md)

> 第三週：寫出可靠又好讀的程式　·　預計 1 小時

## 今天的目標

- 用 `map`、`and_then` 把 `Option`／`Result` 一站一站地加工，不必每次都寫 `match`。
- 會在 `Option` 和 `Result` 之間轉換（`ok`、`ok_or`），並用 `unwrap_or` 系列提供備案。
- 讀得懂 Yarncat 裡那些一行到底的鏈，例如 `load_settings`。

## 生活小故事：貓零食工廠的輸送帶

小明參加了貓零食工廠的參觀行程。一條長長的輸送帶把雞胸肉送過好幾站：清洗、切塊、烘乾、包裝。導覽員說，每一站只負責一件事，做完就交給下一站。

有一站特別有意思：品管站。品管員看到形狀不合格、或是烘焦的肉塊，就直接把它從輸送帶上撥下去。被撥下去的那塊，後面的切塊、烘乾、包裝都不會再碰它，整條線也不用停下來討論「這塊壞的要怎麼辦」。

另一站叫「秤重分裝」，它從不丟掉任何東西，只是把每一塊肉換成一包裝好的零食。導覽員說：「有東西進來，就一定有東西出去，只是樣子變了。」

輸送帶最後面，有一位員工專門顧著出貨箱。如果某天原料全被品管站擋下來，箱子裡什麼都沒有，他就從倉庫搬一箱預備庫存出來，保證出貨不開天窗。

小明回家後想起 Yarncat 讀設定檔的程式也是這樣：找路徑、讀檔、解析，任何一站失敗，就直接用預設設定，整條線一口氣寫完。

| 故事裡 | Rust 裡 |
| --- | --- |
| 一站接一站的輸送帶 | 一連串的方法呼叫（鏈） |
| 秤重分裝：只把東西換個樣子 | `map(f)`：有值就轉換，沒值保持沒值 |
| 品管站：可能把東西撥下去 | `and_then(f)`：轉換本身也可能失敗 |
| 被撥下去的，後面都不再處理 | `None`／`Err` 會一路傳到最後 |
| 沒貨就搬預備庫存 | `unwrap_or(v)`、`unwrap_or_default()` |

## 原理

### 1. 為什麼需要組合子？

昨天學會用 `match` 和 `?` 處理 `Option`、`Result`。但有時候你只是想「有值就加工一下，沒值就算了」，每次都寫 `match` 太囉唆：

```rust
let len = match name {
    Some(n) => Some(n.len()),
    None => None,
};
// 等於
let len = name.map(|n| n.len());
```

這些幫你做常見處理的方法叫**組合子**（combinator）。它們的參數多半是閉包 `|x| ...`（第 20 天會詳細講），現在先把它讀成「拿到 `x` 之後要做的事」。

### 2. `map`：換個樣子

```rust
Some(3).map(|x| x * 2);          // Some(6)
None::<i32>.map(|x| x * 2);      // None：沒值就直接傳下去
Ok::<i32, String>(3).map(|x| x * 2); // Ok(6)；Err 的話原封不動
```

`f` 一定會成功，`map` 只負責「有值的話把它換掉」。

### 3. `and_then`：這一站也可能失敗

```rust
Some("42").and_then(|s| s.parse::<u32>().ok());   // Some(42)
Some("abc").and_then(|s| s.parse::<u32>().ok());  // None
```

`f` 本身回傳 `Option`（或 `Result`）時用 `and_then`。如果這裡用 `map`，會得到 `Some(Some(42))`，盒子裡又裝了一個盒子。

判斷口訣：**`f` 回傳普通的值用 `map`，回傳 `Option`／`Result` 用 `and_then`**。

### 4. 在 `Option` 和 `Result` 之間轉換

```rust
"42".parse::<u32>().ok();          // Result → Option：丟掉錯誤原因
Some(3).ok_or("沒有值");            // Option → Result：None 變成 Err("沒有值")
Err::<u32, _>(e).map_err(|e| e.to_string()); // 換掉錯誤的型別
```

### 5. 最後給個備案

```rust
None.unwrap_or(0);                 // 0
None::<String>.unwrap_or_default();// ""：用型別的預設值
None.unwrap_or_else(|| expensive()); // 需要時才去算備案
```

### 6. 一次問「有沒有，而且符不符合」

```rust
Some(8).is_some_and(|x| x > 5);    // true
None.is_some_and(|x: i32| x > 5);  // false
Ok::<u64, ()>(10).is_ok_and(|n| n < 20); // true
None.is_none_or(|x: i32| x > 5);   // true：沒有值，或有值且符合
Some(3).filter(|x| *x > 5);        // None：不符合條件就變成 None
```

### 7. 什麼時候還是用 `match`？

組合子適合「一條直線的加工流程」。如果每種情況要做很不一樣的事、或要提早 `return`、或鏈長到讀不懂，就回去用 `match` 或 `let ... else`。目標永遠是好讀，不是越短越好。

## 對照 Yarncat

`load_settings`（`main.rs` 第 466–471 行）四行就讀完設定檔：

```rust
fn load_settings(app: &AppHandle) -> Settings {
    settings_path(app)                                      // Option<PathBuf>
        .and_then(|p| std::fs::read_to_string(p).ok())       // 讀檔：可能失敗 → Option<String>
        .and_then(|s| serde_json::from_str(&s).ok())         // 解析 JSON：可能失敗 → Option<Settings>
        .unwrap_or_default()                                 // 任何一站失敗：用預設設定
}
```

三站都可能失敗：找不到設定資料夾、檔案不存在、JSON 壞掉。每一站都用 `and_then`，最後 `unwrap_or_default()`。設定檔上面的註解說得很直接：「讀不到或格式不對就用預設值，設定檔壞掉也開得起來」。`diary_add` 讀日記檔（第 673–676 行）也是同一招：日記壞了就從頭記，不值得因為它開不起來。

`link.rs` 的 `parse_beacon`（第 602–605 行）處理別人從網路送來的 JSON，每個欄位都是一條小鏈：

```rust
id: v["id"].as_str().filter(|s| valid_id(s))?.to_string(),
name: v["name"].as_str().map(clean_name).unwrap_or_default(),
port: v["port"].as_u64().and_then(|p| u16::try_from(p).ok()).filter(|&p| p > 0)?,
```

- `id`：要是字串，而且格式合法（`filter`），否則 `?` 讓整則廣播作廢。
- `name`：有就清理一下（`map(clean_name)`），沒有就用空字串。
- `port`：要是數字、放得進 `u16`（`and_then`）、而且不是 0（`filter`），否則作廢。

一行一個欄位，每個欄位的規則一目了然。

## 常見錯誤

### `and_then` 的閉包忘了回傳 `Option`

```text
error[E0308]: mismatched types
 --> src/main.rs:2:37
  |
2 |     let n = Some("42").and_then(|s| s.len());
  |                                     ^^^^^^^ expected `Option<_>`, found `usize`
  |
  = note: expected enum `Option<_>`
             found type `usize`
help: try wrapping the expression in `Some`
  |
2 |     let n = Some("42").and_then(|s| Some(s.len()));
  |                                     +++++       +
```

`s.len()` 一定成功，應該用 `map`，不是 `and_then`。

### 該用 `and_then` 卻用了 `map`

```text
error[E0308]: mismatched types
 --> src/main.rs:2:26
  |
2 |     let n: Option<u32> = Some("42").map(|s| s.parse::<u32>().ok());
  |            -----------   ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `Option<u32>`, found `Option<Option<u32>>`
  |            |
  |            expected due to this
```

看到 `Option<Option<...>>` 就知道：閉包本身已經回傳 `Option` 了，把 `map` 換成 `and_then`。（編譯器這裡建議的 `.expect(...)` 不是好的修法。）

## 題目

| 題目 | 你的練習 | 參考解答 |
| --- | --- | --- |
| 題 1 | `cargo run --bin q1` | `cargo run --example q1` |
| 題 2 | `cargo run --bin q2` | `cargo run --example q2` |
| 題 3（挑戰） | `cargo run --bin q3` | `cargo run --example q3` |

### 題 1：`match` 和鏈各寫一次

先用 `match` 寫 `fn to_num(s: Option<&str>) -> u32`：有值就 `parse::<u32>()`，失敗或沒值都回傳 0；再改寫成一條 `and_then` 加 `unwrap_or` 的鏈。

參考解答的輸出：

```text
Some("42") → match：42，鏈：42
Some("abc") → match：0，鏈：0
None → match：0，鏈：0
用 map 會得到：Some(Some(42))
```

### 題 2：小寫的副檔名

寫 `fn ext_lower(path: &str) -> Option<String>`，用 `Path::new(path).extension()` 加組合子取出小寫副檔名。

提示：`extension()` 回傳 `Option<&OsStr>`（作業系統的字串，不一定是合法 UTF-8）；`to_str()` 把它轉成 `&str`，可能失敗；`to_ascii_lowercase()` 一定成功。

參考解答的輸出：

```text
cat.PNG → Some("png")
README → None
archive.tar.gz → Some("gz")
.hidden → None
dir/photo.JpEg → Some("jpeg")
```

### 題 3（挑戰）：拿掉 `is_some_and`

解釋 `is_some_and` 與 `map(...).unwrap_or(false)` 的差別，並把 `is_picture`（第 69 行）改寫成不用 `is_some_and` 的版本，比較哪個好讀。練習檔的 `main` 會在暫存資料夾建立幾個測試檔案（包括一個名字叫 `folder.png` 的資料夾），確認兩個版本的結果一樣。

參考解答的輸出：

```text
   cat.png → true
 photo.JPG → true
 notes.txt → false
  huge.gif → false
folder.png → false
 ghost.png → false

is_some_and(f) 和 map(f).unwrap_or(false) 結果完全一樣：
  有值：看 f 回答 true 還是 false；沒有值：false。
差別在讀起來：is_some_and 一個名字就說完「有，而且符合」，
map + unwrap_or 要讀到最後才知道「沒有值的時候算 false」。
```

## 小結

- `map`：有值就換個樣子；`and_then`：換的過程也可能失敗。閉包回傳 `Option`／`Result` 就用 `and_then`。
- `ok()`、`ok_or()` 在 `Option` 和 `Result` 之間轉換；`unwrap_or` 系列在最後提供備案。
- `is_some_and`、`is_ok_and`、`filter` 一次問「有沒有，而且符不符合」。
- 鏈適合一條直線的流程；每種情況要做很不一樣的事時，回去用 `match`。

## 延伸閱讀

- [標準函式庫文件：`Option`](https://doc.rust-lang.org/std/option/enum.Option.html)、[`Result`](https://doc.rust-lang.org/std/result/enum.Result.html)：頁面上方有一張「該用哪個方法」的分類表。
- [Rust by Example：Combinators: `map`](https://doc.rust-lang.org/rust-by-example/error/option_unwrap/map.html)、[`and_then`](https://doc.rust-lang.org/rust-by-example/error/option_unwrap/and_then.html)

# Day 15｜Result 與 `?` 運算子

[← Day 14](../day14/README.md)｜[課程總覽](<../30 天學會 Rust（以 Yarncat 為教材）.md>)｜[Day 16 →](../day16/README.md)

> 第三週：寫出可靠又好讀的程式　·　預計 1 小時

## 今天的目標

- 用 `Result<T, E>` 表示「可能失敗」的操作，並用 `match` 處理成功和失敗。
- 用 `?` 讓「一路檢查錯誤」的程式讀起來像一條直線。
- 分清楚什麼時候該回傳錯誤、什麼時候可以 `unwrap`。

## 生活小故事：訂生日餐廳

小明的生日快到了，他想訂一間能帶寵物的餐廳，帶毛球一起慶祝。他打電話過去，店員的回答只會是兩種之一：「訂好了，3 號桌，晚上七點」，或是「抱歉，那天客滿，因為有人包場」。店員不會只「嗯」一聲就掛電話，讓小明自己猜到底有沒有訂到。

慶生計畫有三步：訂餐廳、訂蛋糕、約朋友。小明的原則很簡單：任何一步失敗，就立刻停下來，把失敗的原因告訴一起籌劃的小美，不要繼續往下做。餐廳沒訂到還去訂蛋糕、約朋友，到時候只會更麻煩。

同事阿傑則是另一種風格：打完電話沒等對方回答就掛了，心想「一定訂得到啦」。當天他帶著蛋糕和朋友殺到餐廳門口，才發現大門深鎖，整個計畫在門口當場崩潰。

小明後來把每一步的結果都記在手機備忘錄：成功就寫下桌號，失敗就寫下原因。他發現，只要每一步都先確認、失敗就立刻往上回報，整個計畫讀起來就像一條直線，不會到處都是「如果……那……否則……」。

| 故事裡 | Rust 裡 |
| --- | --- |
| 店員一定給你其中一種回答 | `Result<T, E>`：成功是 `Ok(T)`，失敗是 `Err(E)` |
| 「訂好了，3 號桌」 | `Ok(值)` |
| 「客滿，原因是包場」 | `Err(錯誤)` |
| 任何一步失敗就停下來、往上回報 | `?` 運算子 |
| 阿傑不等回答就認定一定成功 | `unwrap()`：失敗就 panic |
| 計畫讀起來像一條直線 | 用 `?` 讓錯誤處理不打斷主要流程 |

## 原理

### 1. `Result<T, E>`

```rust
enum Result<T, E> {
    Ok(T),    // 成功，帶著結果
    Err(E),   // 失敗，帶著錯誤
}
```

跟昨天的 `Option` 很像，只是「沒有值」換成了「失敗，而且告訴你為什麼」。會失敗的操作都回傳 `Result`：

```rust
let a: Result<i32, _> = "42".parse::<i32>();   // Ok(42)
let b: Result<i32, _> = "abc".parse::<i32>();  // Err(ParseIntError { kind: InvalidDigit })
let text = std::fs::read_to_string("cat.txt"); // 檔案可能不存在：Result<String, io::Error>
```

### 2. 處理 `Result`

```rust
match "42".parse::<i32>() {
    Ok(n) => println!("數字是 {n}"),
    Err(e) => println!("解析失敗：{e}"),
}

let n = "abc".parse::<i32>().unwrap_or(0);  // 失敗就用 0
let ok = "42".parse::<i32>().is_ok();       // true
```

跟 `Option` 一樣，`Result<i32, _>` 不是 `i32`，不先處理失敗的情況，就拿不到裡面的值。

### 3. `?`：失敗就往上丟

一個函式裡如果有好幾步會失敗的操作，每一步都寫 `match` 會變得很長：

```rust
fn read_number(path: &str) -> Result<i32, String> {
    let text = match std::fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) => return Err(e.to_string()),
    };
    match text.trim().parse::<i32>() {
        Ok(n) => Ok(n),
        Err(e) => Err(e.to_string()),
    }
}
```

`?` 就是這個 `match` 的簡寫：**成功就取出值繼續；失敗就把錯誤立刻 `return` 出去**。

```rust
fn read_first_line(path: &str) -> Result<String, std::io::Error> {
    let text = std::fs::read_to_string(path)?;   // 讀不到？直接回傳錯誤
    Ok(text.lines().next().unwrap_or("").to_string())
}
```

有了 `?`，正常流程一路往下寫，錯誤處理只是每行後面的一個小問號。

使用 `?` 有兩個條件：

- 函式本身要回傳 `Result`（或 `Option`），因為 `?` 失敗時要 `return` 一個錯誤出去。
- 錯誤型別要「轉得過去」：`?` 會自動用 `From` 把錯誤轉成函式宣告的錯誤型別，轉不過去就編譯失敗（見「常見錯誤」）。

### 4. 換錯誤型別：`map_err`、`ok_or`

```rust
// io::Error → String
let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;

// Option → Result：None 的時候用這個錯誤
let dir = picture_dir(&app).ok_or("找不到圖片資料夾")?;
```

`|e| e.to_string()` 是閉包（第 20 天），意思是「拿到錯誤 `e`，把它變成文字」。

### 5. `main` 也可以回傳 `Result`

```rust
fn main() -> Result<(), std::io::Error> {
    let text = std::fs::read_to_string("cat.txt")?;
    println!("{text}");
    Ok(())
}
```

`main` 回傳 `Err` 時，程式會印出錯誤並以「失敗」的狀態結束。寫小工具時很方便。

### 6. `unwrap`、`expect`、`panic!`：什麼時候可以用？

`unwrap()` 和 `expect("說明")` 遇到失敗會讓程式 panic（停下來並印出訊息）。它們適合：

- 範例程式、測試程式。
- 「真的不可能失敗」的地方，例如剛檢查過範圍的值。用 `expect` 寫清楚為什麼不可能失敗。

使用者輸入、檔案、網路這些「外面來的東西」隨時可能出錯，一律回傳 `Result`，讓呼叫的人決定怎麼辦。

## 對照 Yarncat

`read_picture`（`main.rs` 第 96–106 行）是前端讀取泡泡圖片的指令，一個函式用了三種錯誤處理寫法：

```rust
async fn read_picture(app: AppHandle, name: String) -> Result<Response, String> {
    let dir = picture_dir(&app).ok_or("找不到圖片資料夾")?;
    if Path::new(&name).file_name() != Some(OsStr::new(&name)) {
        return Err(format!("不是檔名：{name}"));
    }
    let path = dir.join(&name);
    if !is_picture(&path) {
        return Err(format!("不是用得了的圖片：{name}"));
    }
    std::fs::read(&path).map(Response::new).map_err(|e| e.to_string())
}
```

1. `ok_or(...)?`：`picture_dir` 回傳 `Option`，用 `ok_or` 換成 `Result` 再用 `?` 往上丟。
2. `return Err(...)`：主動拒絕。前端只能傳檔名進來，帶了 `../` 或資料夾的一律不讀，防止有人用 `../../` 讀到圖片資料夾以外的檔案（題 3 會仔細看）。
3. `map_err(|e| e.to_string())`：讀檔失敗得到的是 `io::Error`，換成 `String`。為什麼要 `String`？因為 Tauri 指令的錯誤會被傳回前端的 JavaScript 顯示，`String` 最容易傳。

`diary_add`（第 660–694 行）從頭到尾一路用 `?`：

```rust
let path = diary_path(&app).ok_or("找不到圖片資料夾")?;
let _lock = DIARY_LOCK.lock().map_err(|e| e.to_string())?;
// ……
let text = serde_json::to_string_pretty(&diary).map_err(|e| e.to_string())?;
// ……
std::fs::write(&tmp, text).map_err(|e| e.to_string())?;
std::fs::rename(&tmp, &path).map_err(|e| e.to_string())
```

任何一步寫不進去（例如 OneDrive 正在同步這個檔案），錯誤就一路回到前端；前端的程式會把這一分鐘的數字留著，下一分鐘再送一次。最後一行沒有 `?` 也沒有分號：`rename` 的結果直接當成整個函式的回傳值。

## 常見錯誤

### 在回傳 `()` 的函式裡用 `?`

```text
error[E0277]: the `?` operator can only be used in a function that returns `Result` or `Option` (or another type that implements `FromResidual`)
 --> src/main.rs:2:33
  |
1 | fn main() {
  | --------- this function should return `Result` or `Option` to accept `?`
2 |     let n: u16 = "52525".parse()?;
  |                                 ^ cannot use the `?` operator in a function that returns `()`
  |
help: consider adding return type
  |
1 ~ fn main() -> Result<(), Box<dyn std::error::Error>> {
2 |     let n: u16 = "52525".parse()?;
3 |     println!("{n}");
4 +     Ok(())
  |
```

`?` 失敗時要把錯誤 `return` 出去，但 `main` 回傳 `()`，沒地方放錯誤。照 `help:` 讓 `main` 回傳 `Result`，或在這裡改用 `match`。（`Box<dyn std::error::Error>` 的意思是「任何一種錯誤」，第 22 天會講 `Box` 和 `dyn`。）

### `?` 轉不過去的錯誤型別

```text
error[E0277]: `?` couldn't convert the error to `String`
 --> src/main.rs:2:45
  |
1 | fn read_first_line(path: &str) -> Result<String, String> {
  |                                   ---------------------- expected `String` because of this
2 |     let text = std::fs::read_to_string(path)?;
  |                -----------------------------^ the trait `From<std::io::Error>` is not implemented for `String`
  |                |
  |                this can't be annotated with `?` because it has type `Result<_, std::io::Error>`
  |
  = note: the question mark operation (`?`) implicitly performs a conversion on the error value using the `From` trait
```

函式說錯誤是 `String`，但 `read_to_string` 的錯誤是 `io::Error`，`?` 不知道怎麼轉。加上 `.map_err(|e| e.to_string())` 再用 `?`。

### `unwrap` 遇到失敗

```text
thread 'main' (12456) panicked at src/main.rs:2:34:
called `Result::unwrap()` on an `Err` value: ParseIntError { kind: PosOverflow }
```

`"70000".parse::<u16>()` 超出範圍。panic 訊息會把錯誤內容印出來，`PosOverflow` 就是「正數太大」。

## 題目

| 題目 | 你的練習 | 參考解答 |
| --- | --- | --- |
| 題 1 | `cargo run --bin q1` | `cargo run --example q1` |
| 題 2 | `cargo run --bin q2` | `cargo run --example q2` |
| 題 3（挑戰） | `cargo run --bin q3` | `cargo run --example q3` |

### 題 1：解析 port

寫 `fn parse_port(s: &str) -> Result<u16, String>`：不是數字、是 0、超過 65535 都回傳不同的錯誤訊息。

提示：直接 `parse::<u16>()` 的話，`"70000"` 和 `"abc"` 都只是「解析失敗」，分不出來。先解析成範圍比較大的 `u64`，再自己檢查範圍。

參考解答的輸出：

```text
"52525" → Ok(52525)
"abc" → Err("不是數字：「abc」")
"0" → Err("port 不能是 0")
"70000" → Err("port 太大：70000")
"-1" → Err("不是數字：「-1」")
"" → Err("不是數字：「」")
```

### 題 2：只用 `?` 讀第一行

寫 `fn read_first_line(path: &str) -> Result<String, std::io::Error>`，全程只用 `?`，不用 `match`。練習檔的 `main` 會先在暫存資料夾寫一個測試檔，再讀它，最後故意讀一個不存在的檔案。

參考解答的輸出：

```text
第一行是：第一行：毛球醒了
讀不到，錯誤種類：NotFound
```

`e.kind()` 是錯誤的種類，每個作業系統都一樣；直接印 `e` 會得到作業系統自己的說明，例如中文 Windows 是「系統找不到指定的檔案。 (os error 2)」。

### 題 3（挑戰）：只收純檔名

寫 `fn safe_name(name: &str) -> Result<&str, String>`，仿照 `read_picture` 拒絕含 `/`、`\`、`..` 的名字，並解釋為什麼「只收檔名」比「檢查有沒有 `..`」更安全。練習檔裡附了一個「黑名單」版本給你比較。

提示：`Path::new(name).file_name()` 取出路徑的最後一段；是純檔名的話，最後一段就等於整個名字。`r"..\secret.txt"` 是 raw string，裡面的反斜線不是跳脫字元。

參考解答在 Windows 上的輸出：

```text
"cat.png"
  白名單：Ok("cat.png")
  黑名單：Ok("cat.png")
"../secret.txt"
  白名單：Err("不是檔名：../secret.txt")
  黑名單：Err("黑名單拒絕：../secret.txt")
"photos/cat.png"
  白名單：Err("不是檔名：photos/cat.png")
  黑名單：Err("黑名單拒絕：photos/cat.png")
"..\\secret.txt"
  白名單：Err("不是檔名：..\\secret.txt")
  黑名單：Err("黑名單拒絕：..\\secret.txt")
"."
  白名單：Err("不是檔名：.")
  黑名單：Ok(".")
""
  白名單：Err("不是檔名：")
  黑名單：Ok("")
"C:secret.txt"
  白名單：Err("不是檔名：C:secret.txt")
  黑名單：Ok("C:secret.txt")

黑名單漏掉的：
  "." 和 ""：資料夾.join(".") 就是資料夾本身，不是資料夾裡的檔案。
  "C:secret.txt"：在 Windows 上代表「C 槽目前資料夾裡的 secret.txt」，完全跳出圖片資料夾。
黑名單要列出所有作業系統的所有怪招，永遠列不完；
白名單只問一件事：「這是不是一個純檔名？」交給標準函式庫依照目前的作業系統判斷。
```

在 macOS／Linux 上，`..\secret.txt` 和 `C:secret.txt` 的白名單結果會是 `Ok`：在那些系統上，反斜線和冒號都只是普通字元，它們真的就是一個檔名，不會跳出資料夾。白名單會自動依照作業系統判斷，這正是它比黑名單可靠的地方。

## 小結

- 會失敗的操作回傳 `Result<T, E>`；不處理 `Err` 就拿不到 `Ok` 裡的值。
- `?`：成功就取值、失敗就往上回傳，讓主要流程一路寫下去；錯誤型別要轉得過去，必要時用 `map_err`。
- `Option` 要變成 `Result` 用 `ok_or`；`unwrap`、`expect` 只用在測試或真的不可能失敗的地方。
- 檢查外面來的資料時，白名單（只收什麼）比黑名單（擋掉什麼）可靠。

## 延伸閱讀

- 《Rust 程式設計語言》[9.2 Result 與可復原的錯誤](https://rust-lang.tw/book-tw/ch09-02-recoverable-errors-with-result.html)、[9.3 要 panic! 還是不要 panic!](https://rust-lang.tw/book-tw/ch09-03-to-panic-or-not-to-panic.html)
- [Rust by Example：Error handling](https://doc.rust-lang.org/rust-by-example/error.html)

# Day 30｜專題（下）：替毛球貓加一個新功能

[← Day 29](../day29/README.md)｜[課程總覽](<../30 天學會 Rust（以 Yarncat 為教材）.md>)

> 結業專題　·　預計 2 小時（第一次編譯 Yarncat 要多等幾分鐘）

## 今天的目標

- 在真正的 Yarncat 專案裡新增一個 Tauri 指令 `diary_summary`，讓前端可以問「最近 N 天的累計」。
- 替它寫測試，並確認沒有讓原本的程式變差。
- 在狀態視窗加一行「這週摸了 N 次」，親眼看到自己寫的 Rust 被畫面用上。

## 生活小故事：在真正的腳踏車上換零件

小明報名了社區大學的腳踏車維修課。前幾週，老師在教室用一台拆開的示範車，一次教一個零件：煞車怎麼調、變速怎麼校、鏈條怎麼上油。小明每個零件都練得很熟，但他心裡知道：在桌上把零件裝好，跟在一台真的要騎上路的車上換零件，是兩回事。

最後一堂課，老師請大家把自己的腳踏車騎來。題目只有一個：替自己的車裝上一個新的里程計。老師提醒了三件事。第一，動手前先騎一圈，記下這台車原本就有的小毛病，例如後輪有一點偏：那不是你弄壞的，不用急著修，但也別讓它變得更糟。第二，新零件要先在工作台上測好，再裝上車。第三，裝好之後要真的騎出去，確定不會掉鍊、里程計也有在跳，才算完成。

小明照著做。他先把里程計接在工作台的滾輪上試轉，數字正確才拆下來裝到自己的車上；裝好後在社區繞了兩圈，看著里程計一格一格往上跳。他突然發現，這個小零件用到了前面學過的所有東西：鎖螺絲的力道、線路要從哪裡走、怎麼不影響原本的煞車。

| 故事裡 | Rust 裡 |
| --- | --- |
| 教室裡的示範車 | 前 29 天的小練習 |
| 自己真的要騎的車 | 真正的 Yarncat 專案 |
| 新的里程計 | 新的 Tauri 指令 `diary_summary` |
| 先騎一圈，記下原本的小毛病 | 先跑 `cargo test`、`cargo clippy`、`cargo fmt --check`，記下基準 |
| 在工作台上先測好 | 先在這個資料夾的練習檔和測試裡，把 `summary` 寫好 |
| 騎出去確認不會掉鍊 | `npm run tauri dev`，在狀態視窗看到「這週摸了 N 次」 |

## 這個資料夾裡有什麼

```text
day30/
├─ README.md
├─ Cargo.toml
├─ src/bin/
│  ├─ q1.rs                 暖身：在 Tauri 外面先寫好 diary_summary 的邏輯
│  └─ q2.rs                 題 2：替 summary 寫三個測試
├─ examples/
│  ├─ q1.rs                 暖身的參考解答
│  └─ q2.rs                 題 2 的參考解答
└─ yarncat-patch/
   ├─ main-rs.patch         題 1、題 2 對 Yarncat 的完整修改（參考解答）
   └─ status-html.patch     題 3 對狀態視窗的修改（參考解答）
```

真正的修改是在 Yarncat 的專案裡做的。這裡的 `q1`、`q2` 是「工作台」：Yarncat 每改一次都要編譯 Tauri，在這裡先把邏輯寫好、測好，再搬過去，會快很多。

## 步驟

### 1. 準備環境

1. 照第 1 天裝好 Rust（Windows 要有 Visual Studio C++ Build Tools）。
2. 安裝 [Node.js](https://nodejs.org/)（LTS 版即可）。
3. 下載 Yarncat 並切到這門課用的版本：

   ```text
   git clone https://github.com/chyhhwen/Yarncat
   cd Yarncat
   git checkout -b my-diary-summary 779f837
   npm install
   npm run tauri dev
   ```

   第一次 `npm run tauri dev` 會下載並編譯兩百多個 Rust 套件，要等幾分鐘。看到貓出現在螢幕底部就成功了。

### 2. 先記下基準

在動任何程式碼之前，到 `src-tauri` 資料夾跑一次這三個指令，記下結果：

```text
cd src-tauri
cargo test
cargo clippy
cargo fmt --check
```

在 `779f837`、Rust 1.100 上的實測結果：

- `cargo test`：`test result: ok. 5 passed`（`link.rs` 的 5 個測試）。
- `cargo clippy`：已經有 **1 個警告**，在 `main.rs` 第 299 行，建議把 `tick % PLACE_CHECK_TICKS == 0` 改成 `tick.is_multiple_of(PLACE_CHECK_TICKS)`。這是新版 clippy 才加入的建議，舊版 Rust 不會出現。
- `cargo fmt --check`：回報 **48 處差異**（`link.rs` 23 處、`main.rs` 25 處）。Yarncat 是手動排版的，沒有照 rustfmt 的預設寬度，換成任何寬度設定也無法完全一致。

所以完成的標準不是「三個都完全乾淨」，而是**不能比基準更差**：

- 測試全部通過。
- clippy 不能多出新的警告（第 299 行那個想順手修掉也可以，改完 clippy 就乾淨了）。
- `cargo fmt --check` 的差異數量不能增加，代表你新寫的程式碼本身是照 rustfmt 排版的。**不要直接執行 `cargo fmt`**，它會把整個專案幾百行跟你無關的程式碼重新排版，讓你的修改淹沒在一大片差異裡。

這就是故事裡的「先騎一圈，記下原本的小毛病」。

### 3. 暖身：先在工作台寫好邏輯

回到這門課的 `day30` 資料夾，完成 `src/bin/q1.rs` 的 `diary_summary_from_file`：讀 `diary.json`、解析、讀不到就當成空的、天數最多 30、回傳加總。

```text
cd day30
cargo run --bin q1
```

參考解答的輸出（自動在暫存資料夾做一本 10 天的假日記）：

```text
讀取：C:\Users\你\AppData\Local\Temp\yarncat_day30_diary.json
最近 7 天：{"pets": 49, "purr_sec": 210}
要 100 天（最多只給 30 天）：{"pets": 55, "purr_sec": 300}
檔案不存在：{}
```

也可以讀毛球貓真正的日記（只會讀，不會改它）：

```text
cargo run --example q1 -- "C:\Users\你的名字\Pictures\YarnCat\diary.json"
```

### 4. 把 `summary` 和新指令加進 Yarncat

打開 Yarncat 的 `src-tauri/src/main.rs`，在「貓咪日記」區塊、`diary_add` 的後面（`set_diary` 的前面）加上：

```rust
/// 最近 n 天每個欄位的總和。BTreeMap 照日期排好，從最新的一天往回數
fn summary(days: &BTreeMap<String, BTreeMap<String, u64>>, n: usize) -> BTreeMap<String, u64> {
    let mut total = BTreeMap::new();
    for fields in days.values().rev().take(n) {
        for (k, v) in fields {
            let t: &mut u64 = total.entry(k.clone()).or_default();
            *t = t.saturating_add(*v);
        }
    }
    total
}

/// 最近 days 天每個欄位的總和（給前端顯示「這週摸了幾次」）。
/// 不拿 DIARY_LOCK：diary_add 寫的時候先寫暫存檔再改名，這裡只會讀到完整的舊檔或新檔
#[tauri::command]
async fn diary_summary(app: AppHandle, days: usize) -> Result<BTreeMap<String, u64>, String> {
    let path = diary_path(&app).ok_or("找不到圖片資料夾")?;
    let diary: Diary = std::fs::read_to_string(&path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    Ok(summary(&diary.days, days.min(DIARY_DAYS)))
}
```

然後在 `main` 的 `tauri::generate_handler![...]` 裡登記新指令（放在 `diary_add` 下面）：

```rust
            diary_add,
            diary_summary,
            set_diary,
```

忘了登記的話，程式照樣編譯得過，但前端呼叫時會得到「找不到這個指令」的錯誤。

### 5. 寫測試

先在這裡的 `src/bin/q2.rs` 完成三個測試（`cargo test --bin q2`），通過之後，把整個 `mod tests` 貼到 Yarncat `main.rs` 的最底部：

```rust
#[cfg(test)]
mod tests {
    use super::*;

    /// 一天的紀錄：[("pets", 3)] → {"pets": 3}
    fn day(fields: &[(&str, u64)]) -> BTreeMap<String, u64> {
        fields.iter().map(|(k, v)| (k.to_string(), *v)).collect()
    }

    #[test]
    fn summary_of_empty_diary() {
        assert!(summary(&BTreeMap::new(), 7).is_empty());
    }

    #[test]
    fn summary_with_fewer_days_than_asked() {
        let mut days = BTreeMap::new();
        days.insert("2026-12-02".to_string(), day(&[("pets", 1)]));
        let busy = day(&[("pets", 2), ("purr_sec", 30)]);
        days.insert("2026-12-03".to_string(), busy);
        days.insert("2026-12-04".to_string(), day(&[("pets", 3)]));
        let total = summary(&days, 7);
        assert_eq!(total.get("pets"), Some(&6));
        assert_eq!(total.get("purr_sec"), Some(&30));
    }

    #[test]
    fn summary_counts_only_recent_days() {
        let mut days = BTreeMap::new();
        for d in 1..=30 {
            days.insert(format!("2026-11-{d:02}"), day(&[("pets", 1)]));
        }
        for d in 1..=5 {
            days.insert(format!("2026-12-{d:02}"), day(&[("pets", 10)]));
        }
        assert_eq!(summary(&days, 7).get("pets"), Some(&(5 * 10 + 2)));
        assert_eq!(summary(&days, DIARY_DAYS).get("pets"), Some(&(5 * 10 + 25)));
    }
}
```

`summary` 是不碰檔案、不碰視窗的純函式，所以測試完全不用開 Tauri 的視窗（第 26 天的「把純邏輯分出來」）。`main.rs` 裡的 `mod tests` 和 `link.rs` 裡的 `mod tests` 是不同的模組（`tests` 和 `link::tests`），不會衝突。

### 6. 確認沒有變差

再跑一次步驟 2 的三個指令，跟基準比較。參考解答的實測結果：

- `cargo test`：`test result: ok. 8 passed`（原本 5 個，加上新的 3 個）。
- `cargo clippy`：還是只有第 299 行那 1 個警告，沒有新的。
- `cargo fmt --check`：還是 48 處差異，沒有增加。

小插曲：參考解答一開始寫的是 `days.insert("2026-12-03".to_string(), day(&[("pets", 2), ("purr_sec", 30)]));`，差異就變成 49 處：rustfmt 認為這個函式呼叫的參數太長，想把它拆成好幾行。改成先用一個變數 `busy` 接住，就符合 rustfmt 的排版了。用「差異數量」當基準，連這種小地方都抓得到。

### 7. 從前端呼叫

`npm run tauri dev` 重新啟動毛球貓，打開狀態視窗，按 `Ctrl+Shift+I`（macOS 是 `Cmd+Option+I`）打開開發者工具，在 Console 輸入：

```js
await window.__TAURI__.core.invoke('diary_summary', { days: 7 })
```

會得到最近 7 天每個欄位的總和，例如 `{pets: 12, purr_sec: 95, toy_laser_sec: 340}`。Yarncat 的 `tauri.conf.json` 已經開啟 `withGlobalTauri`，所以 `window.__TAURI__` 可以直接用，`index.html`、`status.html` 也都是這樣呼叫其他指令的。

## 題目

| 題目 | 在哪裡做 | 參考解答 |
| --- | --- | --- |
| 題 1 | Yarncat（暖身：`cargo run --bin q1`） | `yarncat-patch/main-rs.patch`（暖身：`cargo run --example q1`） |
| 題 2 | `cargo test --bin q2`，再貼進 Yarncat | `cargo test --example q2`，`main-rs.patch` 最後面 |
| 題 3（結業挑戰） | Yarncat 的 `src/status.html` | `yarncat-patch/status-html.patch` |

### 題 1：完成上面的步驟

完成步驟 1～7。最後在 Console 呼叫 `diary_summary` 拿到數字，就算完成。

### 題 2：三個測試

為 `summary` 寫三個測試：空日記、只有 3 天但問 7 天、超過 30 天。

參考解答的輸出：

```text
running 3 tests
test tests::summary_of_empty_diary ... ok
test tests::summary_counts_only_recent_days ... ok
test tests::summary_with_fewer_days_than_asked ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

### 題 3（結業挑戰）：「這週摸了 N 次」

在狀態視窗（`src/status.html`）加一行「這週摸了 N 次」，呼叫你的新指令顯示出來。然後寫一段 5 行以內的說明：資料從哪裡來、經過哪些函式、為什麼不會讀到寫一半的檔案。能講清楚這一段，你就真的學會 Rust 了。

提示：

- 狀態分頁最下面有一個 `<dl class="facts">`（第 220 行），裡面是「毛色」「配件」「螢幕」三行，照同樣的格式加一行，給它一個 `id`。
- `status.html` 用 `call('指令名稱', { 參數 })` 呼叫 Rust（第 325 行），它在瀏覽器直接打開時會改用 `fake()` 裡的假資料，記得也替新指令加一個假資料。
- 每次打開狀態視窗都會收到 `status-shown` 事件（第 608 行），在那裡重新讀一次，數字才會是最新的。

參考解答的修改（完整內容在 `yarncat-patch/status-html.patch`）：

```html
<div><dt>這週摸了</dt><dd id="fact-week">–</dd></div>
```

```js
function loadWeek() {                                  // 這週摸了幾次：main.rs 的 diary_summary（最近 7 天的加總）
  call('diary_summary', { days: 7 })
    .then(t => { $('fact-week').textContent = `${(t && t.pets) || 0} 次`; })
    .catch(() => { $('fact-week').textContent = '–'; });
}
```

再把 `loadWeek()` 加到 `status-shown` 的處理和開頭的初始化，並在 `fake()` 加上 `case 'diary_summary': return { pets: 42, purr_sec: 300 };`。

參考說法（5 行）：

```text
1. 前端每分鐘把多出來的次數交給 diary_add，它檢查日期和欄位後，加進「圖片\YarnCat\diary.json」。
2. 打開狀態視窗時，status.html 的 loadWeek 用 invoke 呼叫 diary_summary，參數 days 是 7。
3. diary_summary 用 diary_path 找到檔案，讀不到或壞掉就當成空的日記，再把天數限制在 30 以內。
4. summary 從最新的一天往回走 7 天，用 BTreeMap 的 entry 把每個欄位加總，結果變成 JSON 回到前端。
5. diary_add 先寫 diary.json.tmp 再改名，改名一步完成，所以 diary_summary 讀到的不是完整的舊檔就是完整的新檔。
```

### 套用參考解答

想直接看完成後的樣子，在 Yarncat 資料夾執行（路徑換成你放這門課的位置）：

```text
git apply ../Giving-up-on-Rust-after-30-days/day30/yarncat-patch/main-rs.patch
git apply ../Giving-up-on-Rust-after-30-days/day30/yarncat-patch/status-html.patch
```

這兩個 patch 已經在乾淨的 `779f837` 上實際套用過（包括 Windows 把換行轉成 CRLF 的情況），套用後 `cargo test` 8 個測試全部通過。

## 原理回顧：這幾行用到了 30 天裡的哪些東西？

- `#[tauri::command]`：程序式巨集（第 28 天）。
- `async fn`：非同步指令，讀檔不會卡住介面（第 24 天）。
- `Result<..., String>`、`ok_or(...)?`：錯誤處理，找不到圖片資料夾時把訊息傳回前端（第 15 天）。
- `.ok().and_then(...).unwrap_or_default()`：組合子，日記壞掉也不會讓狀態視窗出錯（第 16 天）。
- `#[derive(Deserialize)] #[serde(default)]`：`Diary` 用 derive 拿到「從 JSON 讀回來」的能力（第 18 天）。
- `days.values().rev().take(n)`、`entry().or_default()`：迭代器和 `BTreeMap`（第 14、21 天）。
- `days.min(DIARY_DAYS)`：不信任前端送來的數字，就像第 27 天「讀外來資料一定要設上限」。
- 沒有拿 `DIARY_LOCK`：寫入端用「暫存檔再改名」，讀的一方只會讀到完整的舊檔或新檔（第 23、27 天）。
- `#[cfg(test)] mod tests`、`use super::*`：測試和模組可見性（第 13、26 天）。

## 想一想

`summary` 算的是「最近 7 **筆**有紀錄的日子」，不一定是日曆上的最近 7 天：如果使用者有幾天沒開毛球貓，那幾天在日記裡根本沒有紀錄，`take(7)` 就會一路往前數到更早的日子。

- 對「這週摸了幾次」來說，這樣夠精確嗎？
- 如果要改成真正的「日曆上最近 7 天」，需要知道今天的日期。Rust 標準函式庫沒有現成的日期計算（要另外裝 `chrono` 之類的套件），但前端的 JavaScript 有。你會讓前端把今天的日期當參數傳進來，還是在 Rust 這邊處理？各有什麼好處？

這種問題沒有標準答案，但能想到這一層，就代表你已經在用工程師的方式思考了。

## 結業

恭喜你走完 30 天！你從 `println!` 開始，一路學到所有權、借用、trait、泛型、閉包、迭代器、執行緒、測試，最後在一個真實的桌面程式裡加上了自己的功能，而且知道它為什麼是安全的。

接下來可以：

- 繼續改 Yarncat：狀態視窗還可以顯示「這週玩了幾分鐘雷射光」、「最受寵的一天」（第 29 天的 `top_day`）。
- 做 [Rustlings](https://github.com/rust-lang/rustlings) 的練習，把語法練得更熟。
- 讀完《Rust 程式設計語言》[第 20 章 最終專案：建立多執行緒網頁伺服器](https://rust-lang.tw/book-tw/ch20-00-final-project-a-web-server.html)。
- 想深入 Tauri，從 [Tauri 文件](https://tauri.app/)的「Calling Rust from the Frontend」開始。

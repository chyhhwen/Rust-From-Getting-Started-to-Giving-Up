# Day 27｜檔案與網路 I/O

[← Day 26](../day26/README.md)｜[課程總覽](<../30 天學會 Rust（以 Yarncat 為教材）.md>)｜[Day 28 →](../day28/README.md)

> 第四週：並行、測試與真實世界　·　預計 1 小時

## 今天的目標

- 會用 `std::fs` 讀寫檔案，並用「暫存檔加改名」安全地存檔。
- 會用 `TcpListener`、`TcpStream` 寫一個一行一則的小伺服器。
- 記住讀外來資料的鐵則：一定要設上限。

## 生活小故事：改保單，先寫草稿

小明在幫毛球辦寵物保險，要更新保單上的受益人資料。業務提醒他一個好習慣：不要直接在正本上塗改。先在另一張紙上把新版本整份寫好，確認無誤，再一次把正本換掉。如果寫到一半手機響了、或咖啡打翻了，正本還好好地放在資料夾裡，什麼都沒壞。

小明後來發現，公司的檔案櫃也是同樣的規矩：要更新某份文件，先把新版放進旁邊的「待換」格，等整份放好了，管理員才一個動作把標籤從舊的換到新的。任何人來拿，拿到的要嘛是完整的舊版，要嘛是完整的新版，絕不會拿到半份。

同一天，小明打電話給保險公司。電話是一條一直接通的線，他說一句、對方回一句，順序不會亂，沒聽清楚也能馬上再講一次。寄給朋友的明信片就不一樣了：一張一張寄出去，可能晚到、可能弄丟，也不保證照順序。

客服還有一條規定：每位客戶的一句話最多講兩分鐘。有位客戶一開口就停不下來，講了十分鐘還沒講到重點，客服只好禮貌地掛斷。不然這條線一直被佔著，後面排隊的人都打不進來。

| 故事裡 | Rust 裡 |
| --- | --- |
| 先在另一張紙寫好新版 | 先寫到暫存檔 |
| 一個動作把正本換掉 | `fs::rename`：同一個磁碟上通常一步完成 |
| 拿到的不是舊版就是新版 | 讀檔的人不會讀到寫一半的檔案 |
| 一直接通的電話 | `TcpStream`：可靠、照順序的位元組流 |
| 一張一張寄的明信片 | `UdpSocket`：一包一包的封包，可能遺失 |
| 一句話最多兩分鐘 | 讀外來資料一定要設上限（`take`） |

## 原理

### 1. 最常用的檔案操作

```rust
use std::fs;

fs::create_dir_all("data")?;                       // 建立資料夾（已經存在也沒關係）
fs::write("data/cat.txt", "毛球")?;                 // 寫入（覆蓋整個檔案）
let text = fs::read_to_string("data/cat.txt")?;    // 讀成 String
let bytes = fs::read("data/cat.png")?;             // 讀成 Vec<u8>
fs::rename("data/a.tmp", "data/a.txt")?;           // 改名（目標存在就取代）
fs::remove_file("data/a.txt")?;                    // 刪除
let meta = fs::metadata("data/cat.txt")?;          // 大小、是不是檔案……
for entry in fs::read_dir("data")? { /* …… */ }    // 列出資料夾內容
```

全部回傳 `io::Result`，搭配第 15 天的 `?` 使用。

### 2. 路徑：`Path` 和 `PathBuf`

```rust
use std::path::{Path, PathBuf};

let dir: PathBuf = std::env::temp_dir();           // 擁有的路徑（像 String）
let file = dir.join("diary.json");                 // 接上一段，自動用正確的分隔符號
let tmp = file.with_extension("json.tmp");         // diary.json → diary.json.tmp
let parent: Option<&Path> = file.parent();         // 上一層資料夾
```

`PathBuf` 和 `Path` 的關係，就像 `String` 和 `&str`。不要自己用字串拼 `"\\"` 或 `"/"`，用 `join` 才能同時在 Windows 和 macOS 上正確運作。

### 3. 安全存檔：暫存檔加改名

```rust
fn save_atomic(path: &Path, text: &str) -> std::io::Result<()> {
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, text)?;     // 寫到一半當機：壞掉的是暫存檔
    std::fs::rename(&tmp, path)?;    // 一步換掉正本
    Ok(())
}
```

直接 `fs::write(path, ...)` 的話，寫到一半當機、斷電，或另一個程式剛好在讀，就會得到半個檔案。先寫暫存檔、再改名：同一個磁碟上的改名通常是一步完成的（「原子的」），讀檔的人只會看到完整的舊檔或完整的新檔。暫存檔一定要跟正本放在**同一個資料夾**，跨磁碟的改名就不是一步完成了。

### 4. TCP：可靠的位元組流

伺服器：

```rust
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;

let listener = TcpListener::bind("127.0.0.1:7878")?;   // 在 7878 埠等人連進來
for stream in listener.incoming() {                     // 每來一個連線
    let stream = stream?;
    let reader = BufReader::new(stream.try_clone()?);   // 一份讀
    let mut writer = stream;                            // 一份寫
    for line in reader.lines() {                        // 一行一行讀
        let line = line?;
        writer.write_all(line.as_bytes())?;             // 原封不動寫回去
        writer.write_all(b"\n")?;
    }
}
```

客戶端：`TcpStream::connect("127.0.0.1:7878")?`，之後一樣用 `write_all` 送、用 `BufReader` 讀。

- TCP 只保證「位元組照順序、不遺失」，**不知道哪裡是一則訊息的結尾**。所以要自己約定格式，最簡單的就是「一行一則」，每則訊息後面加 `\n`。
- `TcpStream` 本身不會一行一行讀，要包一層 `BufReader`，它還會減少系統呼叫、讀得比較快。
- 一個連線一個執行緒（第 24 天），一個人慢慢打字才不會擋住其他人。

### 5. UDP：一包一包的封包

```rust
use std::net::UdpSocket;
let socket = UdpSocket::bind("0.0.0.0:52525")?;
socket.set_broadcast(true)?;                        // 要廣播得先打開這個選項（Yarncat 第 347 行）
socket.send_to(b"hello", "192.168.1.255:52525")?;   // 送一包給整個區網
let mut buf = [0u8; 1500];
let (n, from) = socket.recv_from(&mut buf)?;        // 收一包：n 個位元組，從 from 來
```

UDP 不用先建立連線，可以對整個區網廣播，但封包可能遺失、重複或亂序。適合「每隔幾秒喊一聲我在這裡」這種丟了也沒關係的事。

### 6. 讀外來資料，一定要設上限

```rust
let mut buf = Vec::new();
r.by_ref().take(4097).read_until(b'\n', &mut buf)?;   // 最多只讀 4097 個位元組
```

如果用 `lines()` 讀別人送來的資料，對方只要送一行 10 GB、永遠不換行的資料，你的程式就會一直把它往記憶體裡塞，直到記憶體用光。`take(n)` 讓 reader 最多只給你 n 個位元組，讀滿了還沒看到換行，就知道這行太長，可以直接斷線。網路、上傳的檔案、使用者輸入，凡是外面來的資料都要有上限。

## 對照 Yarncat

`save_settings`（`main.rs` 第 474–488 行）和 `diary_add`（第 690–693 行）都用暫存檔加改名：

```rust
let tmp = path.with_extension("json.tmp");
if std::fs::write(&tmp, text).is_ok() {
    let _ = std::fs::rename(&tmp, &path);
}
```

`diary_add` 的註解說明了為什麼：外傳「午睡夢遊記」會讀同一個 `diary.json`，毛球貓剛好在寫的時候，外傳也不會讀到寫一半的檔案。

`link.rs` 的連線是一行一則 JSON：

- `read_line`（第 620–631 行）用 `take(MAX_LINE as u64 + 1)` 最多只讀 4097 個位元組，超過就當成斷線。
- 連線每 3 秒送一個空行當心跳（`KEEPALIVE_EVERY`，第 51、332–335 行），讀取逾時設 10 秒（`READ_TIMEOUT`，第 54、510 行）：10 秒什麼都沒收到，就當作對方已經不在了。網路線被拔掉時，TCP 不一定會馬上發現，心跳和逾時讓程式自己判斷。
- 找人用 UDP 廣播：`bind`（第 346–347 行）建立 socket 並打開廣播選項，`beacon_all`（第 372–386 行）每 2 秒用 `send_to` 對區網喊一聲，`run_loop` 第 316–317 行用 `recv_from` 收別人的廣播，`&buf[..n]` 只把收到的那一段交給 `on_beacon`。

## 常見錯誤

### `TcpStream` 沒有 `read_line`

```text
error[E0599]: no method named `read_line` found for struct `TcpStream` in the current scope
 --> src/main.rs:6:12
  |
6 |     stream.read_line(&mut line).unwrap();
  |            ^^^^^^^^^ method not found in `TcpStream`
```

`read_line`、`lines` 是 `BufRead` 的方法，要先包一層 `BufReader::new(stream)`，並且 `use std::io::BufRead;`。

### 埠已經被佔用

```text
bind：AddrInUse | 一次只能用一個通訊端位址 (通訊協定/網路位址/連接埠)。 (os error 10048)
```

上一次開的伺服器還沒關，或別的程式在用 7878。先按 `Ctrl+C` 關掉舊的伺服器。（錯誤說明文字會依作業系統和語言不同，`AddrInUse` 這個種類是一樣的。）

### 連不上伺服器

```text
connect：ConnectionRefused | 無法連線，因為目標電腦拒絕連線。 (os error 10061)
```

伺服器還沒開。先在另一個終端機啟動伺服器，再執行客戶端。

### 客戶端卡住不動

送出的那一行忘了加 `\n`。伺服器的 `lines()` 一直在等這一行結束，客戶端則一直在等伺服器回覆，兩邊互等。

## 題目

| 題目 | 你的練習 | 參考解答 |
| --- | --- | --- |
| 題 1 | `cargo run --bin q1` | `cargo run --example q1` |
| 題 2 | `cargo run --bin q2` | `cargo run --example q2` |
| 題 3（挑戰） | `cargo run --bin q3` | `cargo run --example q3` |

題 2、3 要開兩個終端機：一個跑伺服器，另一個用 `src/bin/client.rs` 這個測試小工具連過去（Windows 沒有內建 `nc`，所以附了這支程式，不用改它）：

```text
cargo run --bin client             # 自己打字，每按一次 Enter 送出一行
cargo run --bin client -- --demo   # 自動送兩行短的、一行 200 個位元組的長資料
```

### 題 1：安全存檔

寫 `fn save_atomic(path: &Path, text: &str) -> std::io::Result<()>`，用暫存檔加改名實作。

參考解答的輸出：

```text
第一次存檔：{ "pets": 3 }
第二次存檔：{ "pets": 5 }
暫存檔還在嗎？false
```

### 題 2：echo 伺服器

用 `TcpListener` 寫一個 echo 伺服器：每收到一行就回傳同一行。用 `cargo run --bin client` 測試（macOS／Linux 也可以用 `nc localhost 7878`）。

用 `client -- --demo` 測試參考解答時，客戶端的輸出：

```text
送出：哈囉 → 伺服器回：哈囉
送出：毛球想吃罐頭 → 伺服器回：毛球想吃罐頭
送出：（200 個位元組的長資料） → 伺服器回：（200 個位元組的長資料）
```

伺服器那邊（`收到：` 後面那一長串 x 這裡省略）：

```text
echo 伺服器開在 127.0.0.1:7878，按 Ctrl+C 結束
有人連進來：127.0.0.1:51447
收到：哈囉
收到：毛球想吃罐頭
收到：xxxxxxxx……（200 個 x）
127.0.0.1:51447 離開了
```

### 題 3（挑戰）：一行太長就斷線

幫題 2 加上「一行超過 100 位元組就斷線」，做法參考 `read_line` 的 `take`。

用 `client -- --demo` 測試參考解答時，客戶端的輸出：

```text
送出：哈囉 → 伺服器回：哈囉
送出：毛球想吃罐頭 → 伺服器回：毛球想吃罐頭
送出：（200 個位元組的長資料） → 伺服器把連線關掉了
```

伺服器那邊：

```text
有長度上限的 echo 伺服器開在 127.0.0.1:7878（每行最多 100 個位元組），按 Ctrl+C 結束
有人連進來：127.0.0.1:59739
收到：哈囉
收到：毛球想吃罐頭
127.0.0.1:59739 的連線結束（斷線或一行超過 100 個位元組）
```

想一想：為什麼不先用 `lines()` 把整行讀進來，再檢查長度是不是超過 100？

## 小結

- `std::fs` 的函式都回傳 `io::Result`；路徑用 `Path`／`PathBuf` 和 `join` 組，不要自己拼斜線。
- 重要的檔案用「暫存檔加改名」存，讀的人只會看到完整的舊檔或新檔。
- TCP 是照順序的位元組流，要自己約定訊息格式（例如一行一則）；UDP 是一包一包的，可能遺失。
- 讀外來資料一定要設上限，`take(n)` 讓對方無法用一行超長的資料吃光你的記憶體。

## 延伸閱讀

- 《Rust 程式設計語言》[12.2 讀取檔案](https://rust-lang.tw/book-tw/ch12-02-reading-a-file.html)、[20.1 建立單一執行緒的網頁伺服器](https://rust-lang.tw/book-tw/ch20-01-single-threaded.html)
- [標準函式庫文件：`std::fs`](https://doc.rust-lang.org/std/fs/index.html)、[`std::net`](https://doc.rust-lang.org/std/net/index.html)

# Jellie  

初回更新日: 2026/12/14(月)  
最終更新日: 2026/12/14(月)  


## 1. 概要  

本ライブラリは, RustにおいてJSON Lines ( `.jsonl` ) 形式のファイルを簡潔に読み書きするためのクレートです.  
`serde` に対応した任意の構造体やデータ型を対象として, 以下の操作を行えます.  

- JSONLファイルの新規作成および上書き保存 ( `write` )  
- 既存JSONLファイルへのレコード追記 ( `add` )  
- JSONLファイルからの全レコード読み込みとデシリアライズ ( `get` )  


## 2. 前提条件  

### 2.1. 必要な環境  

- Rustツールチェーン ( `cargo` が利用可能な環境 )  
- Git ( GitHub経由で依存関係を取得する場合 )  

### 2.2. 利用側プロジェクトで必要な依存クレート  

任意の自作構造体を読み書きする場合, 利用側のプロジェクトにも `serde` ( `derive` 機能付き ) が必要です.  

- `serde` ( `features = ["derive"]` )  


## 3. インストール  

本ライブラリはGitHubリポジトリ経由で導入します.  

### 3.1. `Cargo.toml` へ追加する  

利用側プロジェクトの `Cargo.toml` の `[dependencies]` に以下を追記します.  

```toml  
[dependencies]
jellie = { git = "https://github.com/norder-lab/jellie" }
serde = { version = "1", features = ["derive"] }
```  

追記後, 以下のコマンドでビルドを実行し, 依存関係が正常に取得・コンパイルされることを確認します.  

```bash  
cargo build
```  

エラーが出ずに完了すれば導入は成功です.  


## 4. 使い方  

### 4.1. 基本的な読み書きの例  

シリアライズおよびデシリアライズ対象の型に `Serialize` と `Deserialize` を実装し, `JsonlFile` 経由で読み書きを行います.  

```rust  
use jellie::{Error, JsonlFile}; 
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, PartialEq)] 
struct User {
    name: String,
    age: u32,
}

fn main() -> Result<(), Error> {
    let file = JsonlFile::new("data.jsonl");

    let initial_users = vec![
        User { name: "john".to_string(), age: 54 },
        User { name: "hanako".to_string(), age: 18 },
    ];

    // 新規作成・上書き保存
    file.write(&initial_users)?;

    // レコードの追記
    let additional_users = vec![
        User { name: "taro".to_string(), age: 25 }, 
    ];
    file.add(&additional_users)?;

    // 全件読み込み
    let loaded: Vec<User> = file.get()?;
    println!("{:?}", loaded);

    Ok(())
}
```  

### 4.2. 生成されるJSONLファイルの形式  

上記のコードを実行すると, `data.jsonl` に1行あたり1つのJSONオブジェクトが出力されます.  

```text  
{"name":"john","age":54}  
{"name":"hanako","age":18}  
{"name":"taro","age":25}  
```  


## 5. API仕様  

### 5.1. `JsonlFile` 構造体  

対象ファイルのパスを保持し, JSONL形式での入出力を提供する構造体です.  

| メソッド | シグネチャ | 説明 |  
|:---|:---|:---|  
| `new` | `pub fn new(p: &str) -> Self` | 対象ファイルパスを指定してインスタンスを生成します. この時点ではファイル操作を行いません. |  
| `write` | `pub fn write<T: Serialize>(&self, items: &[T]) -> Result<(), Error>` | ファイルを新規作成 ( 既存ファイルは上書き ) し, スライス内の全要素を1行ずつJSONとして書き込みます. |  
| `add` | `pub fn add<T: Serialize>(&self, items: &[T]) -> Result<(), Error>` | ファイルの末尾に追記モードで全要素を1行ずつ書き込みます. ファイルが存在しない場合は新規作成します. |  
| `get` | `pub fn get<T: DeserializeOwned>(&self) -> Result<Vec<T>, Error>` | ファイルを1行ずつ読み込み, 型 `T` にデシリアライズした結果を `Vec<T>` として返します. 空行および空白のみの行はスキップします. |  

### 5.2. `Error` 列挙型  

本ライブラリで発生するエラーを表現する列挙型です. `Debug` , `std::fmt::Display` , および `std::error::Error` を実装しているため, `?` 演算子によるエラー伝播や汎用エラー型への変換が可能です.  

| バリアント | 表示メッセージ ( `Display` ) | 主な発生条件 |  
|:---|:---|:---|  
| `Error::CreateFile` | `failed to create file` | `write` 実行時にファイルの作成または上書きオープンに失敗した場合 |  
| `Error::ReadFile` | `failed to read file` | `get` 実行時のファイルオープン・行読み込み失敗, または `add` 実行時のファイルオープン失敗 |  
| `Error::SerdeIo` | `serde I/O error` | `serde_json` によるシリアライズ・デシリアライズ中にI/Oエラーが発生した場合 |  
| `Error::SerdeSyntax` | `JSON syntax error` | 読み込んだ行のJSON構文が不正な場合 |  
| `Error::SerdeData` | `JSON data error` | JSONの構造や型がデシリアライズ先の型 `T` と一致しない場合 |  
| `Error::SerdeEof` | `unexpected EOF while parsing JSON` | JSONのパース中に予期しない終端に到達した場合 |  
| `Error::Writeln` | `failed to write newline` | 各レコード末尾の改行書き込みに失敗した場合 |  


## 6. 注意事項  

- **メモリ消費量:** `get` メソッドはファイルの全行を一度に `Vec<T>` へ読み込む仕様です. 数GB規模の巨大なJSONLファイルを扱う場合はメモリ消費量に注意してください.  
- **空行の扱い:** JSON Lines仕様上, 空行は有効なJSON値ではありませんが, 本ライブラリの `get` メソッドでは空行および空白のみの行を自動的に無視して読み込みます.
- **スレッド安全性・ファイルロック:** 複数スレッドや複数プロセスから同一ファイルへ同時に書き込む場合の排他制御は行っていません. 必要に応じて利用側で同期制御を行ってください.


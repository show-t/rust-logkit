# logkit

`logkit` provides utilities for application logging using the tracing ecosystem.  
`logkit`は、tracing エコシステムを利用したアプリケーションのログ関連ユーティリティを提供します。

## 📦 Features

- Sets up structured logging for the application using tracing and tracing-subscriber.  
  tracing および tracing-subscriber を利用したアプリケーションの構造化ログ設定を行います。
    1. ***Stdout layer*** : outputs logs to the console with a configurable log level (default: info, can be overridden via environment variables).  
       ***標準出力レイヤー*** : 環境変数で設定可能なログレベル（デフォルトは info）のログをコンソールに出力
    2. ***File layer*** : records only ERROR-level logs into a date-based log file inside the application’s log directory.  
       ***ファイルレイヤー*** : ERROR レベルのログのみを、日付付きファイル名のログファイルとしてアプリケーションのログディレクトリに保存

## 📚 Requirements

- Rust 1.70+ (with Cargo)

## 🚀 Getting Started

1. Add to Cargo.toml:
```toml
[dependencies]
logkit = { git = "https://github.com/show-t/rust-logkit" }
```

## 📖 Usage

1. Initialize log settings(tracing):

```rust 
// output -> /usr/local/var/logs/<crate_name>
let _tracing_guard = logkit::tracing_init!();

or

// output -> /usr/local/var/logs/foo
let _tracing_guard = logkit::tracing_init!("foo")
```

## 📁 Project Structure

```
.
├── src/            # Rust source files
│   └── lib.rs
├── target/         # Compiled Rust output
├── cargo.toml      # Cargo configuration
├── .gitignore   
├── LICENSE   
└── README.md       # Project documentation
```

# ℹ️ Infomation

### Log Output Directory

- Default log directories are set according to the OS.:  
  OSごとにデフォルトのログディレクトリを設定しています。:
  - macOS: `/usr/local/var/logs/<name>`
  - Linux: `/var/logs/<name>`
  - Windows: `%USERPROFILE%\logs\<name>`
- Write permissions may be required. If necessary, adjust permissions or the directory.  
  書き込み権限が必要な場合があります。必要に応じて、権限設定あるいはディレクトリを変更してください。

## 📄 License

This project is licensed under the MIT License.
See the [LICENSE](./LICENSE) file for more details.
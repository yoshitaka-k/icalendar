//! iCalendar モジュール

mod keyword;
mod metadata;
mod event;
mod datetime;
mod parse;
mod serialize;

/// メタデータ構造体を公開
pub use metadata::Metadata;
/// イベント情報構造体を公開
pub use event::Event;
/// 日時構造体を公開
pub use datetime::DateTime;

// 必要なクレートを読み込む
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};

/// iCalendar ファイルを解析する構造体
///
/// ファイルを読み込んで、イベントブロックを解析して返す
/// 返り値は Vec<Event> で、各要素はイベントの情報
pub struct ICalendar {
    path: Option<PathBuf>,
    timezone: Option<String>,
}

impl ICalendar {
    /// 新しいインスタンスを作成する
    /// * `path` ファイルのパス
    /// * `return` 新しいインスタンス
    pub fn new() -> Self {
        Self {
            path: None,
            timezone: None,
        }
    }

    /// ファイルのパスからインスタンスを作成する
    /// * `path` ファイルのパス
    /// * `return` 新しいインスタンス
    // pub fn from_path<P: AsRef<Path>>(path: P) -> Self {
    pub fn from_path(path: impl AsRef<Path>) -> Self {
        Self {
            path: Some(path.as_ref().to_path_buf()),
            timezone: None,
        }
    }

    /// タイムゾーンを取得する
    /// * `return` タイムゾーン
    pub fn timezone(&self) -> Option<&str> {
        self.timezone.as_deref()
    }

    /// ファイルを読み込む
    ///
    /// ファイルを読み込んで、改行されている場合は前の行に追加する
    /// 改行されていない場合は新しい行として追加する
    /// 返り値は Vec<String> で、各要素は行の文字列
    fn read_lines(&self) -> Vec<String> {
        let Some(ref path) = self.path else {
            log::error!("No path specified");
            return Vec::new();
        };

        let file = File::open(path)
            .expect(&format!("Failed to open file: {}", path.display()));
        let reader = BufReader::new(file);

        let with_prefix = [b" ", b"\t"];
        let strip_prefix = [' ', '\t'];

        let mut contents = Vec::<Vec<u8>>::new();

        for result in reader.lines().map(
            |line| line.expect(&format!("Failed to read line."))
        ).collect::<Vec<String>>() {
            // 改行されている場合
            if with_prefix
                .iter()
                .any(|&p| result.as_bytes().starts_with(p))
            {
                if let Some(last) = contents.last_mut() {
                    let line = strip_prefix
                        .iter()
                        .find_map(|&p| result.strip_prefix(p))
                        .expect(&format!("Failed to strip prefix."));
                    last.extend(line.bytes());
                }
            } else {
                contents.push(result.into_bytes());
            }
        }

        // String に変換
        let mut results = Vec::<String>::new();
        for content in contents {
            results.push(String::from_utf8(content).unwrap());
        }

        results
    }
}

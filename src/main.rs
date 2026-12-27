mod icalendar;
mod event;

/// ブロックの始まり
const BEGIN: &str = "BEGIN:";
/// ブロックの終わり
const END: &str = "END:";
/// タイムゾーンブロックの名前（BEGIN:VTIMEZONE 〜 END:VTIMEZONE）
const VTIMEZONE: &str = "VTIMEZONE";
/// イベントブロックの名前（BEGIN:VEVENT 〜 END:VEVENT）
const VEVENT: &str = "VEVENT";
/// アラームブロックの名前（BEGIN:VALARM 〜 END:VALARM）
const VALARM: &str = "VALARM";

// タイムゾーン

/// タイムゾーン
const TZID: &str = "TZID";

// イベント

/// 開始
const DTSTART: &str = "DTSTART";
/// 終了
const DTEND: &str = "DTEND";
/// タイトル
const SUMMARY: &str = "SUMMARY";

// サンプル

/// サンプルICSファイルのパス
const SAMPLE_ICS_PATH: &str = "./sample/sample.ics";

use std::io;
use std::path::PathBuf;
use icalendar::ICalendar;

/// メイン関数
fn main() -> io::Result<()> {
    env_logger::init();

    let mut icalendar = ICalendar::new(PathBuf::from(SAMPLE_ICS_PATH));
    let events = icalendar.parse();

    log::info!("timezone: {:?}", icalendar.timezone());
    log::info!("--------------------------------");

    for event in events {
        log::info!("{:?}", event);
        log::info!("--------------------------------");
    }

    Ok(())
}

//! シリアライズするモジュール

use super::keyword::*;
use super::{ICalendar, Event, Metadata};
use super::event::DateTime;

impl ICalendar {
    /// シリアライズする
    ///
    /// イベント情報をシリアライズして返す
    /// 返り値は String で、iCalendar ファイルの内容
    pub fn serialize(&mut self, events: &Vec<Event>, metadata: &Metadata) -> String {
        let mut serialized = String::new();
        serialized.push_str(&format!("{}{}", BEGIN, VCALENDAR));
        serialized.push_str("\n");

        // METADATA
        self.metadata(&mut serialized, metadata);

        // EVENTS
        self.events(&mut serialized, events);

        serialized.push_str(&format!("{}{}", END, VCALENDAR));
        serialized.push_str("\n");

        serialized
    }

    /// イベントをシリアライズする
    /// * `serialized` シリアライズされた文字列
    /// * `events` イベント
    /// * `return` シリアライズされた文字列
    fn events(&mut self, serialized: &mut String, events: &Vec<Event>) {
        for event in events {
            self.event(serialized, event);
        }
    }

    /// イベントをシリアライズする
    /// * `serialized` シリアライズされた文字列
    /// * `event` イベント
    /// * `return` シリアライズされた文字列
    fn event(&mut self, serialized: &mut String, event: &Event) {
        serialized.push_str(&format!("{}{}", BEGIN, VEVENT));
        serialized.push_str("\n");
        serialized.push_str(&format!("{}:{}", UID, event.uid()));
        serialized.push_str("\n");
        serialized.push_str(&format!("{}:{}", DTSTAMP, event.timestamp()));
        serialized.push_str("\n");
        self.datetime(serialized, DTSTART, event.start());
        self.datetime(serialized, DTEND, event.end());
        serialized.push_str(&format!("{}:{}", SUMMARY, event.summary()));
        serialized.push_str("\n");
        if !event.description().is_empty() {
            serialized.push_str(&format!("{}:{}", DESCRIPTION, event.description()));
            serialized.push_str("\n");
        }
        serialized.push_str(&format!("{}{}", END, VEVENT));
        serialized.push_str("\n");
    }

    /// 日時をシリアライズする
    /// * `serialized` シリアライズされた文字列
    /// * `datetime` 日時
    /// * `return` シリアライズされた文字列
    fn datetime(&mut self, serialized: &mut String, keyword: &str, datetime: &DateTime) {
        if datetime.value().is_empty() {
            return;
        }

        let value = match (
            datetime.value().len(),
            datetime.timezone(),
        ) {
            // 日付の形式が 8 桁（20261206）で、タイムゾーンがない場合は VALUE=DATE を追加
            (8, None) => format!("{};VALUE=DATE:{}", keyword, datetime.value()),
            // 日付の形式が 8 桁（20261206）で、タイムゾーンがある場合は VALUE=DATE を追加
            (8, Some(timezone)) => format!("{};TZID={};VALUE=DATE:{}", keyword, timezone, datetime.value()),
            // 日時の形式が 15 桁（20261206T120000）で、タイムゾーンがない場合
            (15, None) => format!("{}:{}", keyword, datetime.value()),
            // 日時の形式が 15 桁（20261206T120000）で、タイムゾーンがある場合
            (15, Some(timezone)) => format!("{};TZID={}:{}", keyword, timezone, datetime.value()),
            // 日時の形式が 16 桁（20261206T120000Z）で、タイムゾーンがない場合
            (16, None) => format!("{}:{}", keyword, datetime.value()),
            // 日時の形式が 16 桁（20261206T120000Z）で、タイムゾーンがある場合
            (16, Some(timezone)) => format!("{};TZID={}:{}", keyword, timezone, datetime.value()),
            // それ以外の場合
            (_, _) => format!("{}:{}", keyword, datetime.value()),
        };

        serialized.push_str(&value);
        serialized.push_str("\n");
    }

    /// メタデータをシリアライズする
    /// * `serialized` シリアライズされた文字列
    /// * `metadata` メタデータ
    /// * `return` シリアライズされた文字列
    fn metadata(&mut self, serialized: &mut String, metadata: &Metadata) {
        // COMMON
        serialized.push_str(&format!("{}:{}", PRODID, metadata.product_id()));
        serialized.push_str("\n");
        serialized.push_str(&format!("{}:{}", VERSION, metadata.version()));
        serialized.push_str("\n");
        serialized.push_str(&format!("{}:{}", CALSCALE, metadata.calendar_scale()));
        serialized.push_str("\n");

        // TIMEZONE
        serialized.push_str(&format!("{}{}", BEGIN, VTIMEZONE));
        serialized.push_str("\n");
        serialized.push_str(&format!("{}:{}", TZID, metadata.timezone_id()));
        serialized.push_str("\n");

        // STANDARD
        serialized.push_str(&format!("{}{}", BEGIN, STANDARD));
        serialized.push_str("\n");
        serialized.push_str(&format!("{}:{}", DTSTART, metadata.datetime_start()));
        serialized.push_str("\n");
        serialized.push_str(&format!("{}:{}", TZOFFSETFROM, metadata.timezone_offset_from()));
        serialized.push_str("\n");
        serialized.push_str(&format!("{}:{}", TZOFFSETTO, metadata.timezone_offset_to()));
        serialized.push_str("\n");
        serialized.push_str(&format!("{}:{}", TZNAME, metadata.timezone_name()));
        serialized.push_str("\n");
        serialized.push_str(&format!("{}{}", END, STANDARD));
        serialized.push_str("\n");

        // END
        serialized.push_str(&format!("{}{}", END, VTIMEZONE));
        serialized.push_str("\n");
    }
}

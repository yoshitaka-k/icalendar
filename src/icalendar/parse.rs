//! パースするモジュール

use super::keyword::{
    BEGIN, END,
    VTIMEZONE, TZID,
    VEVENT, VALARM,
    UID, DTSTAMP,
    DTSTART, DTEND,
    SUMMARY, DESCRIPTION,
};
use super::{ICalendar, Event};

impl ICalendar {
    /// パースする
    ///
    /// ファイルを読み込んで、イベントブロックを解析して返す
    /// 返り値は Vec<Event> で、各要素はイベントの情報
    pub fn parse(&mut self) -> Vec<Event> {
        let mut is_event = false;
        let mut is_alarm = false;
        let mut is_timezone = false;
        let mut event = Event::new();
        let mut events = Vec::<Event>::new();

        let results = self.read_lines();
        for line in &results {
            // タイムゾーンブロックを判定
            self.timezone_block(line, &mut is_timezone);

            // イベントブロックを判定
            if !self.event_block(
                line,
                &mut event,
                &mut events,
                &mut is_event,
                &mut is_alarm,
            ) {
                continue;
            }
        }

        events
    }

    /// イベントを設定する
    /// * `line` 行
    /// * `event` イベント
    /// * `events` イベントのリスト
    /// * `is_event` イベントブロックのフラグ
    /// * `is_alarm` アラームブロックのフラグ
    /// * `return` スキップした場合は false、それ以外は true
    fn event_block(&mut self,
        line: &str,
        event: &mut Event,
        events: &mut Vec<Event>,
        is_event: &mut bool,
        is_alarm: &mut bool,
    ) -> bool {
        // BEGIN:VEVENT で始まる行はブロックを新規作成
        if self.is_begin(line, VEVENT) {
            *is_event = true;
            *event = Event::new();

        // END:VEVENT で始まる行はブロックを保存
        } else if self.is_end(line, VEVENT) {
            *is_event = false;
            events.push(event.clone());

        // is_event が true の場合は Event に追加
        } else if *is_event {
            // アラームブロックを判定
            self.alarm_block(line, is_alarm);
            if *is_alarm { return false; }

            // 開始
            match line.starts_with(DTSTART) {
                true => {
                    // タイムゾーンを取得
                    if let Some(value) = self.split_timezone(line) {
                        event.start_mut().set_timezone(&value);
                    }

                    // 開始時刻を取得
                    if let Some(value) = self.split_value(line) {
                        event.start_mut().set_value(&value);
                    }
                },
                false => (),
            }

            // 終了
            match line.starts_with(DTEND) {
                true => {
                    // タイムゾーンを取得
                    if let Some(value) = self.split_timezone(line) {
                        event.end_mut().set_timezone(&value);
                    }

                    // 終了時刻を取得
                    if let Some(value) = self.split_value(line) {
                        event.end_mut().set_value(&value);
                    }
                },
                false => (),
            }
            // 固有識別子
            match line.starts_with(UID) {
                true => {
                    if let Some(value) = self.split_value(line) {
                        event.set_uid(&value);
                    }
                },
                false => (),
            }
            // 更新日時
            match line.starts_with(DTSTAMP) {
                true => {
                    if let Some(value) = self.split_value(line) {
                        event.set_dtstamp(&value);
                    }
                },
                false => (),
            }
            // タイトル
            match line.starts_with(SUMMARY) {
                true => {
                    if let Some(value) = self.split_value(line) {
                        event.set_summary(&value);
                    }
                },
                false => (),
            }
            // 説明
            match line.starts_with(DESCRIPTION) {
                true => {
                    if let Some(value) = self.split_value(line) {
                        event.set_description(&value);
                    }
                },
                false => (),
            }
        }

        true
    }

    /// アラームを設定する
    /// * `line` 行
    /// * `is_alarm` アラームブロックのフラグ
    fn alarm_block(&mut self,
        line: &str,
        is_alarm: &mut bool,
    ) {
        // BEGIN:VALARM で始まる行を判定
        if self.is_begin(line, VALARM) {
            *is_alarm = true;

        // END:VALARM で始まる行を判定
        } else if self.is_end(line, VALARM) {
            *is_alarm = false;
        }
    }

    /// タイムゾーンを設定する
    /// * `line` 行
    /// * `is_timezone` タイムゾーンブロックのフラグ
    fn timezone_block(&mut self,
        line: &str,
        is_timezone: &mut bool,
    ) {
        // タイムゾーンブロックの場合
        if self.is_begin(line, VTIMEZONE) {
            *is_timezone = true;
        } else if self.is_end(line, VTIMEZONE) {
            // タイムゾーンブロックの終わり
            *is_timezone = false;
        } else if *is_timezone {
            // TZID: で始まる行を判定
            if line.starts_with(TZID) {
                if let Some(value) = self.split_value(line) {
                    self.timezone = Some(value);
                }
            }
        }
    }

    /// ブロックの始まりを判定する
    ///
    /// 行が BEGIN: で始まり、ブロックの名前が一致する場合は true
    /// それ以外は false
    fn is_begin(&self, line: &str, block: &str) -> bool {
        line.strip_prefix(BEGIN) == Some(block)
    }

    /// ブロックの終わりを判定する
    ///
    /// 行が END: で始まり、ブロックの名前が一致する場合は true
    /// それ以外は false
    fn is_end(&self, line: &str, block: &str) -> bool {
        line.strip_prefix(END) == Some(block)
    }

    /// タイムゾーンを分割する
    ///
    /// 行を ;TZID: で分割して、タイムゾーンを返す
    /// 返り値は Option<String> で、タイムゾーンが存在しない場合は None
    fn split_timezone(&self, line: &str) -> Option<String> {
        // : で分割して左側を取得、TZID とか VALUE とかが入っている
        line.split_once(":").and_then(|(value, _)| {
            // ; で分割して探す
            value.split(";").skip(1).find_map(|v| {
                // TZID を除去して値を取得
                v.strip_prefix(TZID).and_then(|v| v.strip_prefix("=").map(|v| {
                    v.trim_matches('"').to_string()
                }))
            })
        })
    }

    /// 値を分割する
    ///
    /// 行を : で分割して、値を返す
    /// 返り値は Option<String> で、値が存在しない場合は None
    fn split_value(&self, line: &str) -> Option<String> {
        line.split_once(":").map(|(_, value)| value.to_string())
    }
}

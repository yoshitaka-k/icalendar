//! イベント情報構造体を定義するモジュール

use super::datetime::DateTime;

/// イベント情報構造体
#[derive(Debug, Clone, Default)]
pub struct Event {
    uid: String,
    dtstamp: String,
    start: DateTime,
    end: DateTime,
    summary: String,
    description: String,
}
impl Event {
    /// 新しいインスタンスを作成する
    /// * `return` 新しいインスタンス
    pub fn new() -> Self {
        Self::default()
    }

    /// デフォルトのインスタンスを作成する
    /// * `return` デフォルトのインスタンス
    pub fn default() -> Self {
        Self {
            uid: String::new(),
            dtstamp: String::new(),
            start: DateTime::new(),
            end: DateTime::new(),
            summary: String::new(),
            description: String::new(),
        }
    }

    pub fn uid(&self) -> &str {
        &self.uid
    }

    pub fn timestamp(&self) -> &str {
        &self.dtstamp
    }

    pub fn start(&self) -> &DateTime {
        &self.start
    }

    pub fn end(&self) -> &DateTime {
        &self.end
    }

    pub fn summary(&self) -> &str {
        &self.summary
    }

    pub fn description(&self) -> &str {
        &self.description
    }

    pub(crate) fn start_mut(&mut self) -> &mut DateTime {
        &mut self.start
    }

    pub(crate) fn end_mut(&mut self) -> &mut DateTime {
        &mut self.end
    }

    pub fn set_uid(&mut self, uid: &str) {
        self.uid = uid.to_string();
    }

    pub fn set_dtstamp(&mut self, dtstamp: &str) {
        self.dtstamp = dtstamp.to_string();
    }

    pub fn set_start(&mut self, start: &str, timezone: Option<&str>) {
        self.start = DateTime::from_date(start);
        if let Some(timezone) = timezone {
            self.start.set_timezone(timezone);
        }
    }

    pub fn set_end(&mut self, end: &str, timezone: Option<&str>) {
        self.end = DateTime::from_date(end);
        if let Some(timezone) = timezone {
            self.end.set_timezone(timezone);
        }
    }

    pub fn set_summary(&mut self, summary: &str) {
        self.summary = summary.to_string();
    }

    pub fn set_description(&mut self, description: &str) {
        self.description = description.to_string();
    }
}

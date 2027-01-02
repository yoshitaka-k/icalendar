//! イベント情報構造体を定義するモジュール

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

    pub(crate) fn set_uid(&mut self, uid: &str) {
        self.uid = uid.to_string();
    }

    pub(crate) fn set_dtstamp(&mut self, dtstamp: &str) {
        self.dtstamp = dtstamp.to_string();
    }

    pub(crate) fn set_summary(&mut self, summary: &str) {
        self.summary = summary.to_string();
    }

    pub(crate) fn set_description(&mut self, description: &str) {
        self.description = description.to_string();
    }
}

/// 日時構造体
#[derive(Debug, Clone, Default)]
pub struct DateTime {
    value: String,
    timezone: Option<String>,
}
impl DateTime {
    /// 新しいインスタンスを作成する
    /// * `return` 新しいインスタンス
    pub fn new() -> Self {
        Self::default()
    }

    /// デフォルトのインスタンスを作成する
    /// * `return` デフォルトのインスタンス
    pub fn default() -> Self {
        Self {
            value: String::new(),
            timezone: None,
        }
    }

    /// 日付からインスタンスを作成する
    /// * `date` 日付
    /// * `return` 新しいインスタンス
    pub fn from_date(date: &str) -> Self {
        Self {
            value: date.to_string(),
            timezone: None,
        }
    }

    pub fn value(&self) -> &str {
        &self.value
    }

    pub fn timezone(&self) -> Option<&str> {
        self.timezone.as_deref()
    }

    pub(crate) fn set_value(&mut self, value: &str) {
        self.value = value.to_string();
    }

    pub(crate) fn set_timezone(&mut self, timezone: &str) {
        self.timezone = Some(timezone.to_string());
    }
}

//! 日時構造体を定義するモジュール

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


#[derive(Debug, Clone)]
pub struct DateTime {
    pub value: String,
    pub timezone: Option<String>,
}
impl DateTime {
    fn new() -> Self {
        Self {
            value: String::new(),
            timezone: None,
        }
    }
}

/// イベント構造体
#[derive(Debug, Clone)]
pub struct Event {
    pub start: DateTime,
    pub end: DateTime,
    pub summary: String,
}
impl Event {
    /// 新しいインスタンスを作成する
    /// * `return` 新しいインスタンス
    pub fn new() -> Self {
        Self {
            start: DateTime::new(),
            end: DateTime::new(),
            summary: String::new(),
        }
    }
}

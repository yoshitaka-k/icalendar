//! メタデータを定義するモジュール

// デフォルトの値
/// 所有者
const DEFAULT_AUTHOR: &str = "";
/// 製品名
const DEFAULT_PRODUCT_NAME: &str = "";
/// プロダクトID
const DEFAULT_PRODUCT_ID: &str = "-////JA";
/// 規格バージョン
const DEFAULT_VERSION: &str = "2.0";
/// グレゴリオ暦を使用
const DEFAULT_CALENDAR_SCALE: &str = "GREGORIAN";
/// タイムゾーンID
const DEFAULT_TIMEZONE_ID: &str = "Asia/Tokyo";
/// 標準時間の開始日時
const DEFAULT_DATETIME_START: &str = "19701101T020000";
/// タイムゾーンの名前
const DEFAULT_TIMEZONE_NAME: &str = "JST";
/// タイムゾーンのオフセット（FROM）
const DEFAULT_TIMEZONE_OFFSET_FROM: &str = "+0900";
/// タイムゾーンのオフセット（TO）
const DEFAULT_TIMEZONE_OFFSET_TO: &str = "+0900";

/// メタデータ
#[derive(Debug, Clone, Default)]
pub struct Metadata {
    // COMMON
    /// 所有者
    author: String,
    /// 製品名
    product_name: String,
    /// プロダクトID
    product_id: String,
    /// 規格バージョン
    version: String,
    /// グレゴリオ暦を使用
    calendar_scale: String,

    // TIMEZONE
    /// タイムゾーンID
    timezone_id: String,

    // STANDARD
    /// 標準時間の開始日時
    datetime_start: String,
    /// タイムゾーンのオフセット（FROM）
    timezone_offset_from: String,
    /// タイムゾーンのオフセット（TO）
    timezone_offset_to: String,
    /// タイムゾーンの名前
    timezone_name: String,
}
impl Metadata {
    /// 新しいインスタンスを作成する
    /// * `author` 所有者
    /// * `product_name` 製品名
    /// * `return` 新しいインスタンス
    pub fn new(author: &str, product_name: &str) -> Self {
        let mut metadata = Self {
            author: author.to_string(),
            product_name: product_name.to_string(),
            ..Self::default()
        };
        metadata.set_product_id();
        metadata
    }

    /// デフォルトのインスタンスを作成する
    /// * `return` デフォルトのインスタンス
    pub fn default() -> Self {
        Self {
            author: DEFAULT_AUTHOR.to_string(),
            product_name: DEFAULT_PRODUCT_NAME.to_string(),
            product_id: DEFAULT_PRODUCT_ID.to_string(),
            version: DEFAULT_VERSION.to_string(),
            calendar_scale: DEFAULT_CALENDAR_SCALE.to_string(),
            timezone_id: DEFAULT_TIMEZONE_ID.to_string(),
            datetime_start: DEFAULT_DATETIME_START.to_string(),
            timezone_name: DEFAULT_TIMEZONE_NAME.to_string(),
            timezone_offset_from: DEFAULT_TIMEZONE_OFFSET_FROM.to_string(),
            timezone_offset_to: DEFAULT_TIMEZONE_OFFSET_TO.to_string(),
        }
    }

    /// 所有者を設定する
    /// * `author` 所有者
    /// * `return` 所有者を設定したインスタンス
    pub fn set_author(&mut self, author: &str) -> &mut Self {
        self.author = author.to_string();
        self.set_product_id();
        self
    }

    /// 製品名を設定する
    /// * `product_name` 製品名
    /// * `return` 製品名を設定したインスタンス
    pub fn set_product_name(&mut self, product_name: &str) -> &mut Self {
        self.product_name = product_name.to_string();
        self.set_product_id();
        self
    }

    /// プロダクトIDを設定する
    fn set_product_id(&mut self) {
        self.product_id = format!("-//{}//{}//JA", self.author, self.product_name);
    }

    // COMMON

    /// プロダクトIDを取得する
    pub fn product_id(&self) -> &str {
        &self.product_id
    }

    /// 規格バージョンを取得する
    pub fn version(&self) -> &str {
        &self.version
    }

    /// グレゴリオ暦を使用を取得する
    pub fn calendar_scale(&self) -> &str {
        &self.calendar_scale
    }

    // TIMEZONE

    /// タイムゾーンIDを取得する
    pub fn timezone_id(&self) -> &str {
        &self.timezone_id
    }

    // STANDARD

    /// 標準時間の開始日時を取得する
    pub fn datetime_start(&self) -> &str {
        &self.datetime_start
    }

    /// タイムゾーンの名前を取得する
    pub fn timezone_name(&self) -> &str {
        &self.timezone_name
    }

    /// タイムゾーンのオフセット（FROM）を取得する
    pub fn timezone_offset_from(&self) -> &str {
        &self.timezone_offset_from
    }

    /// タイムゾーンのオフセット（TO）を取得する
    pub fn timezone_offset_to(&self) -> &str {
        &self.timezone_offset_to
    }
}

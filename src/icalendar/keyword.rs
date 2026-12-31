//! キーワードを定義するモジュール

// 初め終わりのキーワード（BEGIN: 〜 END:）

/// ブロックの始まり
pub(super) const BEGIN: &str = "BEGIN:";
/// ブロックの終わり
pub(super) const END: &str = "END:";

// ブロックの名前

/// カレンダーブロックの名前（BEGIN:VCALENDAR 〜 END:VCALENDAR）
pub(super) const VCALENDAR: &str = "VCALENDAR";
/// タイムゾーンブロックの名前（BEGIN:VTIMEZONE 〜 END:VTIMEZONE）
pub(super) const VTIMEZONE: &str = "VTIMEZONE";
/// 標準時間の名前（BEGIN:STANDARD 〜 END:STANDARD）
pub(super) const STANDARD: &str = "STANDARD";
/// イベントブロックの名前（BEGIN:VEVENT 〜 END:VEVENT）
pub(super) const VEVENT: &str = "VEVENT";
/// アラームブロックの名前（BEGIN:VALARM 〜 END:VALARM）
pub(super) const VALARM: &str = "VALARM";

// metadataのキーワード

/// プロダクト・アイデンティティ
pub(super) const PRODID: &str = "PRODID";
/// バージョン
pub(super) const VERSION: &str = "VERSION";
/// カレンダーのスケール
pub(super) const CALSCALE: &str = "CALSCALE";

// タイムゾーン

/// タイムゾーン
pub(super) const TZID: &str = "TZID";

// 標準時間のキーワード

/// タイムゾーンのオフセット
pub(super) const TZOFFSETFROM: &str = "TZOFFSETFROM";
/// タイムゾーンのオフセット
pub(super) const TZOFFSETTO: &str = "TZOFFSETTO";
/// タイムゾーンの名前
pub(super) const TZNAME: &str = "TZNAME";

// イベント

/// 固有識別子
pub(super) const UID: &str = "UID";
/// 更新日時
pub(super) const DTSTAMP: &str = "DTSTAMP";
/// 開始
pub(super) const DTSTART: &str = "DTSTART";
/// 終了
pub(super) const DTEND: &str = "DTEND";
/// タイトル
pub(super) const SUMMARY: &str = "SUMMARY";
/// 説明
pub(super) const DESCRIPTION: &str = "DESCRIPTION";

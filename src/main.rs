use std::io;
use std::path::{Path, PathBuf};
use std::fs::{create_dir_all, write};
use icalendar::{ICalendar, Metadata};

/// サンプルICSファイルのパス
const SAMPLE_ICS_PATH: &str = "./sample/sample.ics";

/// サンプル ICS ファイルを出力するパス
const OUTPUT_ICS_PATH: &str = "./output/output.ics";

/// メイン関数
fn main() -> io::Result<()> {
    env_logger::init();

    // サンプル ICS ファイルをパース
    let path = SAMPLE_ICS_PATH;
    // let path = Path::new(SAMPLE_ICS_PATH);
    // let path = PathBuf::from(SAMPLE_ICS_PATH);
    let mut icalendar = ICalendar::from_path(path);
    let events = icalendar.parse();

    log::info!("timezone: {:?}", icalendar.timezone());
    log::info!("--------------------------------");

    for event in &events {
        log::info!("{:?}", event);
        log::info!("--------------------------------");
    }

    // お試し用にメタデータを設定
    let metadata = Metadata::new("yoshitaka-k", "Solythm");

    // シリアライズ
    let serialized = icalendar.serialize(&events, &metadata);
    log::info!("serialized:\n{}", serialized);

    // お試し用に出力
    create_dir_all(PathBuf::from(OUTPUT_ICS_PATH).parent().unwrap())?;
    write(OUTPUT_ICS_PATH, serialized)?;
    log::info!("output: {}", OUTPUT_ICS_PATH);

    Ok(())
}

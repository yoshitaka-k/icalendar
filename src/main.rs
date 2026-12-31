use std::io;
use std::path::PathBuf;
use icalendar::ICalendar;

/// サンプルICSファイルのパス
const SAMPLE_ICS_PATH: &str = "./sample/sample.ics";

/// メイン関数
fn main() -> io::Result<()> {
    env_logger::init();

    let mut icalendar = ICalendar::new(PathBuf::from(SAMPLE_ICS_PATH));
    let events = icalendar.parse();

    log::info!("timezone: {:?}", icalendar.timezone());
    log::info!("--------------------------------");

    for event in &events {
        log::info!("{:?}", event);
        log::info!("--------------------------------");
    }

    Ok(())
}

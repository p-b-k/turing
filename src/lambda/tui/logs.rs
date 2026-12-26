////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// Application Logging Support
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

use std::{
    sync::{
        Arc, Mutex,
        mpsc::{Receiver, Sender},
    },
    time::SystemTime,
};

use log::{Level, Log, Metadata, Record};

pub struct LogWriter {
    messages: Arc<Mutex<Vec<LogEntry>>>,
    rx: Receiver<LogEntry>,
}

impl LogWriter {
    pub fn from(messages: Arc<Mutex<Vec<LogEntry>>>, rx: Receiver<LogEntry>) -> LogWriter {
        LogWriter { messages, rx }
    }
}

pub struct LALog {
    tx: Sender<LogEntry>,
}

impl LALog {
    pub fn new(tx: Sender<LogEntry>) -> LALog {
        LALog { tx }
    }
}

impl Log for LALog {
    fn enabled(&self, _: &Metadata<'_>) -> bool {
        true
    }

    fn log(&self, rec: &Record<'_>) {
        // TODO implement
        let msg = rec.args().to_string();
        let time = SystemTime::now();
        let topic_str = rec.target().to_string();
        let topic = match topic_str.rsplit("::").next() {
            Option::Some(s) => s.to_string(),
            Option::None => topic_str.clone(),
        };

        let _ = self.tx.send(LogEntry {
            level: rec.level(),
            msg,
            topic,
            time,
        });
    }

    fn flush(&self) {
        // Do Nothing
    }
}

pub fn start_logger(logger: &LogWriter) {
    for msg in &logger.rx {
        // println!("{msg:?}");
        let mut m = logger.messages.lock().unwrap();
        m.push(msg);
    }
}

#[derive(Debug, PartialEq, Clone)]
pub struct LogEntry {
    pub level: Level,
    pub time: SystemTime,
    pub topic: String,
    pub msg: String,
}

impl LogEntry {
    pub fn icon(&self) -> &str {
        level_icon(&self.level)
    }
}

pub fn level_icon(level: &Level) -> &str {
    match level {
        Level::Error => "\u{274c}",
        Level::Warn => "\u{26a0}\u{fe0f}",
        Level::Info => "\u{2139}\u{fe0f}",
        Level::Debug => "\u{2692}\u{fe0f}",
        Level::Trace => "\u{2692}\u{fe0f}",
    }
}

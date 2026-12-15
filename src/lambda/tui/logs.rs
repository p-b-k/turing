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

        let _ = self.tx.send(LogEntry {
            level: rec.level(),
            msg,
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

// #[derive(Debug, PartialEq, Clone, Eq, Ord, PartialOrd)]
// pub enum LogLevel {
//     Error,
//     Warn,
//     Info,
//     Debug,
//     Trace,
// }

#[derive(Debug, PartialEq, Clone)]
pub struct LogEntry {
    pub level: Level,
    pub time: SystemTime,
    pub msg: String,
}

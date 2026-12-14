////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// Application Logging Support
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

use std::{
    sync::{Arc, Mutex, mpsc::{Sender, Receiver}},
    time::SystemTime,
};

use log::{Record, Metadata, Log};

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
    pub fn new (tx : Sender<LogEntry>) -> LALog { LALog { tx }}
}

impl Log for LALog {
    fn enabled (&self, _ : &Metadata<'_>) -> bool {
        true
    }    

    fn log (&self, rec : &Record<'_>) {
        // TODO implement
        let level = match rec.level() {
           log::Level::Trace => LogLevel::Trace,  
           log::Level::Debug => LogLevel::Debug,  
           log::Level::Info => LogLevel::Info,  
           log::Level::Warn => LogLevel::Warn,  
           log::Level::Error=> LogLevel::Error,  
        };

        let msg = rec.args().to_string();
        let time = SystemTime::now();

        let _ = self.tx.send(LogEntry{level, msg, time});

    }

    fn flush (&self) {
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

#[derive(Debug, PartialEq, Clone, Eq, Ord, PartialOrd)]
pub enum LogLevel {
    Error,
    Warn,
    Info,
    Debug,
    Trace,
}

#[derive(Debug, PartialEq, Clone)]
pub struct LogEntry {
    pub level: LogLevel,
    pub time: SystemTime,
    pub msg: String,
}

#[cfg(test)]
mod tests {
    use color_eyre::eyre::Result;

    use super::*;

    #[test]
    fn find_single_betas_test() -> Result<()> {
        assert!(LogLevel::Error < LogLevel::Warn);
        assert!(LogLevel::Error < LogLevel::Info);
        assert!(LogLevel::Error < LogLevel::Debug);
        assert!(LogLevel::Error < LogLevel::Trace);
        assert!(LogLevel::Warn < LogLevel::Info);
        assert!(LogLevel::Warn < LogLevel::Debug);
        assert!(LogLevel::Warn < LogLevel::Trace);
        assert!(LogLevel::Info < LogLevel::Debug);
        assert!(LogLevel::Info < LogLevel::Trace);
        assert!(LogLevel::Debug < LogLevel::Trace);
        Ok(())
    }
}

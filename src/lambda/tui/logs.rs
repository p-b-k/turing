////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// Application Logging Support
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

use std::{sync::{Mutex, Arc, mpsc::Receiver}, time::SystemTime};

pub struct LLogger {
    messages : Arc<Mutex<Vec<LogEntry>>>,
    rx : Receiver<LogEntry>,
}

impl LLogger {
    pub fn from(messages : Arc<Mutex<Vec<LogEntry>>>, rx : Receiver<LogEntry>) -> LLogger {
        LLogger { messages, rx }
    }
}

pub fn start_logger (logger : &LLogger) {
    for msg in &logger.rx {
        // println!("{msg:?}");
        let mut m = logger.messages.lock().unwrap();
        m.push(msg);
    }
}

#[derive(Debug, PartialEq, Clone)]
pub enum LogLevel {
    Error,
    Warn,
    Debug,
    Info,
}

#[derive(Debug, PartialEq, Clone)]
pub struct LogEntry {
    pub level: LogLevel,
    pub time: SystemTime,
    pub msg: String,
}

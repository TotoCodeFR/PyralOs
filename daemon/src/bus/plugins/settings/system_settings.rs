use std::{
    sync::Mutex,
};

pub struct SystemSettings {
    connection: Mutex<sqlite::Connection>,
}

impl SystemSettings {
    pub fn new() -> Self {
        let connection = match sqlite::open("/var/lib/pyralos/settings.db") {
            Ok(conn) => conn,
            Err(_) => return Self {
                connection: Mutex::new(sqlite::open(":memory:").expect("Failed to open in-memory DB")),
            },
        };

        let _ = connection.execute(
            "CREATE TABLE IF NOT EXISTS settings (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );"
        );

        Self {
            connection: Mutex::new(connection),
        }
    }

    pub fn get_setting(&self, key: &str) -> String {
        let connection = match self.connection.lock() {
            Ok(connection) => connection,
            Err(_) => return String::new(),
        };

        let mut statement = match connection.prepare("SELECT value FROM settings WHERE key = ?") {
            Ok(statement) => statement,
            Err(_) => return String::new(),
        };

        if statement.bind((1, key)).is_err() {
            return String::new();
        }

        match statement.next() {
            Ok(sqlite::State::Row) => statement.read::<String, _>("value").unwrap_or_default(),
            Ok(sqlite::State::Done) | Err(_) => String::new(),
        }
    }

    pub fn set_setting(&self, key: &str, value: &str) -> bool {
        let connection = match self.connection.lock() {
            Ok(connection) => connection,
            Err(_) => return false,
        };

        let mut statement =
            match connection.prepare("INSERT OR REPLACE INTO settings (key, value) VALUES (?, ?)") {
                Ok(statement) => statement,
                Err(_) => return false,
            };

        if statement.bind((1, key)).is_err() {
            return false;
        }

        if statement.bind((2, value)).is_err() {
            return false;
        }

        statement.next().is_ok()
    }
}

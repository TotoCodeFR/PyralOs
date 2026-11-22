use std::{
    collections::{hash_map::Entry, HashMap},
    fmt,
    path::PathBuf,
    sync::Mutex,
};

use uzers::os::unix::UserExt;

#[derive(Debug)]
enum SettingsError {
    LockPoisoned,
    UserNotFound(u32),
    CreateConfigDir { path: PathBuf, source: std::io::Error },
    OpenDatabase { path: PathBuf, source: sqlite::Error },
    InitSchema(sqlite::Error),
    Prepare(sqlite::Error),
    Bind(sqlite::Error),
    Step(sqlite::Error),
    Read(sqlite::Error),
}

impl fmt::Display for SettingsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LockPoisoned => write!(f, "settings connection lock is poisoned"),
            Self::UserNotFound(uid) => write!(f, "no user found for uid {uid}"),
            Self::CreateConfigDir { path, source } => {
                write!(f, "failed to create {}: {source}", path.display())
            }
            Self::OpenDatabase { path, source } => {
                write!(f, "failed to open {}: {source}", path.display())
            }
            Self::InitSchema(source) => write!(f, "failed to initialize schema: {source}"),
            Self::Prepare(source) => write!(f, "failed to prepare statement: {source}"),
            Self::Bind(source) => write!(f, "failed to bind parameter: {source}"),
            Self::Step(source) => write!(f, "failed to step statement: {source}"),
            Self::Read(source) => write!(f, "failed to read column: {source}"),
        }
    }
}

impl std::error::Error for SettingsError {}

pub struct UserSettings {
    connections: Mutex<HashMap<u32, sqlite::Connection>>,
}

impl UserSettings {
    pub fn new() -> Self {
        Self {
            connections: Mutex::new(HashMap::new()),
        }
    }

    fn open_connection(uid: u32) -> Result<sqlite::Connection, SettingsError> {
        let user = uzers::get_user_by_uid(uid).ok_or(SettingsError::UserNotFound(uid))?;

        let config_dir = user.home_dir().join(".config").join("pyralos");
        std::fs::create_dir_all(&config_dir).map_err(|source| SettingsError::CreateConfigDir {
            path: config_dir.clone(),
            source,
        })?;

        let db_path = config_dir.join("settings.db");
        let connection = sqlite::open(&db_path).map_err(|source| SettingsError::OpenDatabase {
            path: db_path,
            source,
        })?;

        connection
            .execute(
                "CREATE TABLE IF NOT EXISTS settings (
                    key TEXT PRIMARY KEY,
                    value TEXT NOT NULL
                );

                INSERT OR IGNORE INTO settings (key, value) VALUES ('theme', 'dark');
                INSERT OR IGNORE INTO settings (key, value) VALUES ('lang', 'en');",
            )
            .map_err(SettingsError::InitSchema)?;

        Ok(connection)
    }

    fn with_connection<T>(
        &self,
        uid: u32,
        operation: impl FnOnce(&sqlite::Connection) -> Result<T, SettingsError>,
    ) -> Result<T, SettingsError> {
        let mut connections = self
            .connections
            .lock()
            .map_err(|_| SettingsError::LockPoisoned)?;

        let connection = match connections.entry(uid) {
            Entry::Occupied(entry) => entry.into_mut(),
            Entry::Vacant(entry) => entry.insert(Self::open_connection(uid)?),
        };

        operation(connection)
    }

    pub fn get_setting(&self, uid: u32, key: &str) -> String {
        let result = self.with_connection(uid, |connection| {
            let mut statement = connection
                .prepare("SELECT value FROM settings WHERE key = ?")
                .map_err(SettingsError::Prepare)?;

            statement.bind((1, key)).map_err(SettingsError::Bind)?;

            match statement.next().map_err(SettingsError::Step)? {
                sqlite::State::Row => statement.read::<String, _>("value").map_err(SettingsError::Read),
                sqlite::State::Done => Ok(String::new()),
            }
        });

        match result {
            Ok(value) => value,
            Err(error) => {
                eprintln!("user_settings: failed to get '{key}' for uid {uid}: {error}");
                String::new()
            }
        }
    }

    pub fn set_setting(&self, uid: u32, key: &str, value: &str) -> bool {
        let result = self.with_connection(uid, |connection| {
            let mut statement = connection
                .prepare(
                    "INSERT INTO settings (key, value)
                     VALUES (?, ?)
                     ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                )
                .map_err(SettingsError::Prepare)?;

            statement.bind((1, key)).map_err(SettingsError::Bind)?;
            statement.bind((2, value)).map_err(SettingsError::Bind)?;

            match statement.next().map_err(SettingsError::Step)? {
                sqlite::State::Done => Ok(true),
                sqlite::State::Row => Ok(false),
            }
        });

        match result {
            Ok(saved) => saved,
            Err(error) => {
                eprintln!("user_settings: failed to set '{key}' for uid {uid}: {error}");
                false
            }
        }
    }
}

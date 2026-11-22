use zbus::{interface, message::Header, Connection};

use super::user_settings::UserSettings;
use super::system_settings::SystemSettings;

async fn resolve_uid(
    connection: &Connection,
    header: &Header<'_>,
) -> Option<u32> {
    let sender = header.sender()?.to_string();

    let reply = connection
        .call_method(
            Some("org.freedesktop.DBus"),
            "/org/freedesktop/DBus",
            Some("org.freedesktop.DBus"),
            "GetConnectionUnixUser",
            &(sender,),
        )
        .await
        .ok()?;

    reply.body().deserialize::<u32>().ok()
}

#[interface(name = "org.pyralos.Daemon.UserSettings")]
impl UserSettings {
    async fn get_user_setting(
        &self,
        key: &str,
        #[zbus(connection)] connection: &Connection,
        #[zbus(header)] header: Header<'_>,
    ) -> String {
        let Some(uid) = resolve_uid(connection, &header).await else {
            return String::new();
        };

        self.get_setting(uid, key)
    }

    async fn set_user_setting(
        &self,
        key: &str,
        value: &str,
        #[zbus(connection)] connection: &Connection,
        #[zbus(header)] header: Header<'_>,
    ) -> bool {
        let Some(uid) = resolve_uid(connection, &header).await else {
            return false;
        };

        self.set_setting(uid, key, value)
    }
}

#[interface(name = "org.pyralos.Daemon.SystemSettings")]
impl SystemSettings {
    async fn get_system_setting(
        &self,
        key: &str
    ) -> String {
        self.get_setting(key)
    }

    async fn set_system_setting(
        &self,
        key: &str,
        value: &str,
    ) -> bool {
        self.set_setting(key, value)
    }
}

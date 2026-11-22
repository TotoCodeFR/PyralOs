pub mod settings;

use zbus::connection::Builder;

pub fn register(builder: Builder<'_>) -> zbus::Result<Builder<'_>> {
    let user_settings = settings::user_settings::UserSettings::new();
    let system_settings = settings::system_settings::SystemSettings::new();

    Ok(builder
        .serve_at(
            "/org/pyralos/Daemon/UserSettings",
            user_settings,
        )
        .serve_at(
            "/org/pyralos/Daemon/SystemSettings",
            system_settings
        )
    )
}

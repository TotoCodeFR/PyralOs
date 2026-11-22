use std::error::Error;
use zbus::connection;

pub async fn start() -> Result<connection::Connection, Box<dyn Error>> {
    let builder = connection::Builder::session()
        .name("org.pyralos.Daemon");

    let conn = crate::bus::plugins::register(builder)?
        .build()
        .await?;

    Ok(conn)
}

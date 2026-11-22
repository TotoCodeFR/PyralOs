mod bus;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("[daemon]: starting up");

    let _conn = bus::handler::start().await?;

    println!("[daemon]: running");
    std::future::pending::<()>().await;

    Ok(())
}

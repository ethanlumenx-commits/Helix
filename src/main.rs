use helix::db::connection;
use helix::logger;
use tracing::info;

#[tokio::main]
async fn main() {
    let _guard = logger::init_logger();
    let pool = connection::connect()
        .await.expect("Failed to connect to the database");

    info!("Connected to the database");
}

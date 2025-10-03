mod db;
mod models;
mod axum_server;
mod warp_server;

#[tokio::main]
async fn main() {
    // Start Axum
    tokio::spawn(async {
        axum_server::run_axum().await;
    });

    // Start Warp
    warp_server::run_warp().await;
}

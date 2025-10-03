use axum::{
    extract::Query,
    http::StatusCode,
    response::Json,
    routing::get,
    Router, Server,
};
use crate::db::{get_shares, open_db_secondary_read_only};
use crate::models::{PplnsSharesParams, PplnsSharesResponse};
use std::net::SocketAddr;

pub async fn run_axum() {
    let axum_app = Router::new().route("/pplns-shares", get(axum_handler));
    let axum_addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    println!("Axum server listening on {}", axum_addr);

    Server::bind(&axum_addr)
        .serve(axum_app.into_make_service())
        .await
        .unwrap();
}

async fn axum_handler(
    Query(params): Query<PplnsSharesParams>,
) -> Result<Json<PplnsSharesResponse>, (StatusCode, String)> {
    let db = open_db_secondary_read_only(
        "/home/raunak/p2pool/p2pool-v2/store.db",
        "/tmp/rocksdb_axum_secondary",
    )
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("DB error: {}", e)))?;

    let shares = get_shares(&db, &params);
    Ok(Json(PplnsSharesResponse { shares }))
}

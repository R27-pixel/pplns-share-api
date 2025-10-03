use warp::{Filter, Rejection, Reply};
use crate::db::{get_shares, open_db_secondary_read_only};
use crate::models::{PplnsSharesParams, PplnsSharesResponse};
use std::net::SocketAddr;

pub async fn run_warp() {
    let warp_routes = warp::path("pplns-shares")
        .and(warp::get())
        .and(warp::query::<PplnsSharesParams>())
        .and_then(warp_handler);

    let warp_addr = SocketAddr::from(([127, 0, 0, 1], 3001));
    println!("Warp server listening on {}", warp_addr);

    warp::serve(warp_routes).run(warp_addr).await;
}

async fn warp_handler(params: PplnsSharesParams) -> Result<impl Reply, Rejection> {
    let db = open_db_secondary_read_only(
        "/home/raunak/p2pool/p2pool-v2/store.db",
        "/tmp/rocksdb_warp_secondary",
    )
    .map_err(|_| warp::reject::not_found())?;

    let shares = get_shares(&db, &params);
    Ok(warp::reply::json(&PplnsSharesResponse { shares }))
}

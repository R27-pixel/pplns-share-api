use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
pub struct SimplePplnsShare {
    pub difficulty: u64,
    pub btcaddress: String,
    pub workername: String,
    pub timestamp: u64,
}

#[derive(Deserialize)]
pub struct PplnsSharesParams {
    pub start_time: u64,
    pub end_time: u64,
    pub limit: usize,
}

#[derive(Serialize)]
pub struct PplnsSharesResponse {
    pub shares: Vec<SimplePplnsShare>,
}

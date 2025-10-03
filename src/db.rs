use crate::models::{SimplePplnsShare, PplnsSharesParams};
use ciborium::de::from_reader;
use rocksdb::{DB, Options};
use std::io::Cursor;

pub fn open_db_secondary_read_only(path: &str, secondary_path: &str) -> Result<DB, rocksdb::Error> {
    let mut opts = Options::default();
    opts.create_if_missing(false);
    opts.create_missing_column_families(true);

    let cf_names = vec!["default", "share"];
    DB::open_cf_as_secondary(&opts, path, secondary_path, &cf_names)
}

pub fn get_shares(db: &DB, params: &PplnsSharesParams) -> Vec<SimplePplnsShare> {
    let cf = db.cf_handle("share").expect("Missing 'share' column family");
    let iter = db.iterator_cf(&cf, rocksdb::IteratorMode::Start);

    let mut results = Vec::new();

    for item in iter {
        if results.len() >= params.limit {
            break;
        }

        if let Ok((_key, value)) = item {
            let cursor = Cursor::new(value.as_ref());
            if let Ok(share) = from_reader::<SimplePplnsShare, _>(cursor) {
                if share.timestamp >= params.start_time && share.timestamp <= params.end_time {
                    results.push(share);
                }
            }
        }
    }

    results
}

use serde::Serialize;
use sqlx::{Error as SqlxError, PgPool};

#[derive(Serialize, Debug)]
pub struct ApiKeyDetails {
    pub hashed_api_key: String,
}

pub async fn get_api_key(
    pool: &PgPool,
    hashed_api_key: String,
) -> Result<ApiKeyDetails, SqlxError> {
    sqlx::query_as!(
        ApiKeyDetails,
        "SELECT hashed_api_key FROM api_keys WHERE hashed_api_key = $1",
        hashed_api_key
    )
    .fetch_one(pool)
    .await
    .map_err(|err| {
        if matches!(err, SqlxError::RowNotFound) {
            eprintln!("API Key {} not found.", hashed_api_key);
        } else {
            eprintln!(
                "Failed to fetch API key details for ID {}: {:?}",
                hashed_api_key, err
            );
        }
        err
    })
}

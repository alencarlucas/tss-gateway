use deadpool_redis::{
    Pool,
    redis::{AsyncCommands, RedisError},
};

pub async fn get(redis_pool: &Pool, key: &str) -> Result<Option<String>, RedisError> {
    let mut conn = redis_pool.get().await.unwrap();
    conn.get(key).await
}

pub async fn set(redis_pool: &Pool, key: &str, value: &str) -> Result<(), RedisError> {
    let mut conn = redis_pool.get().await.unwrap();
    conn.set(key, value).await
}

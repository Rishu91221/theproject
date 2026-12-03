use redis::AsyncCommands;

pub struct RedisClient {
    pub pool: redis::aio::ConnectionManager,
}

impl RedisClient {
    pub async fn connect(url: &str) -> anyhow::Result<Self> {
        let client = redis::Client::open(url)?;
        let pool = client.get_connection_manager().await?;
        Ok(Self { pool })
    }

    pub async fn set(&mut self, key: &str, value: &str, ttl_secs: u64) -> anyhow::Result<()> {
        let _: () = self.pool.set_ex(key, value, ttl_secs).await?;
        Ok(())
    }

    pub async fn get(&mut self, key: &str) -> anyhow::Result<Option<String>> {
        let result: Option<String> = self.pool.get(key).await?;
        Ok(result)
    }

    pub async fn del(&mut self, key: &str) -> anyhow::Result<()> {
        let _: () = self.pool.del(key).await?;
        Ok(())
    }

    pub async fn incr(&mut self, key: &str) -> anyhow::Result<u64> {
        let result: u64 = self.pool.incr(key, 1).await?;
        Ok(result)
    }

    pub async fn expire(&mut self, key: &str, ttl_secs: u64) -> anyhow::Result<()> {
        let _: () = self.pool.expire(key, ttl_secs as i64).await?;
        Ok(())
    }
}

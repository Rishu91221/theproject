use sqlx::PgPool;

pub async fn sweep_expired(pg: &PgPool) -> Result<u64, sqlx::Error> {
    let requeued = sqlx::query(
        r#"
        UPDATE tasks
        SET state = 'queued',
            attempts = attempts + 1,
            delivered_at = NULL,
            updated_at = NOW()
        WHERE state = 'delivered'
          AND delivered_at IS NOT NULL
          AND delivered_at < NOW() - INTERVAL '5 minutes'
          AND attempts + 1 < max_attempts
        "#,
    )
    .execute(pg)
    .await?
    .rows_affected();

    let failed = sqlx::query(
        r#"
        UPDATE tasks
        SET state = 'failed',
            attempts = attempts + 1,
            updated_at = NOW()
        WHERE state = 'delivered'
          AND delivered_at IS NOT NULL
          AND delivered_at < NOW() - INTERVAL '5 minutes'
          AND attempts + 1 >= max_attempts
        "#,
    )
    .execute(pg)
    .await?
    .rows_affected();

    Ok(requeued + failed)
}
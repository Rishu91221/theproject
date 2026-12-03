#[derive(Debug, Default)]
pub struct AuditFilter {
    pub actor: Option<String>,
    pub action: Option<String>,
    pub from_time: Option<chrono::DateTime<chrono::Utc>>,
    pub to_time: Option<chrono::DateTime<chrono::Utc>>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

impl AuditFilter {
    pub fn to_sql(&self) -> (String, Vec<String>) {
        let mut clauses = Vec::new();
        let mut params = Vec::new();
        let mut idx = 1;

        if let Some(actor) = &self.actor {
            clauses.push(format!("actor = ${}", idx));
            params.push(actor.clone());
            idx += 1;
        }
        if let Some(action) = &self.action {
            clauses.push(format!("action = ${}", idx));
            params.push(action.clone());
            // idx is not incremented after the last use — silence the warning
            let _ = idx;
        }

        let where_clause = if clauses.is_empty() {
            String::new()
        } else {
            format!("WHERE {}", clauses.join(" AND "))
        };

        let limit = self.limit.unwrap_or(100);
        let offset = self.offset.unwrap_or(0);
        let sql = format!(
            "SELECT id, actor, action, target, timestamp FROM audit_events {} ORDER BY timestamp DESC LIMIT {} OFFSET {}",
            where_clause, limit, offset
        );
        (sql, params)
    }
}

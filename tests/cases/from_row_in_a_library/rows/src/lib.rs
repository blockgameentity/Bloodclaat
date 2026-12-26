//! Rows of a library, each a derived `FromRow`.
pub mod versions {
    use sqlx::PgPool;

    #[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
    pub struct PupilHandIn {
        pub exam_id: i64,
        pub handed_in_at: Option<String>,
        pub reopened: bool,
    }

    #[derive(Debug, Clone, sqlx::FromRow)]
    pub struct Kind {
        pub kind: String,
        pub sent_total: i64,
    }

    pub async fn hand_ins(pool: &PgPool) -> Result<Vec<PupilHandIn>, sqlx::Error> {
        sqlx::query_as::<_, PupilHandIn>("SELECT exam_id, handed_in_at, reopened FROM t ORDER BY kind").fetch_all(pool).await
    }

    pub async fn kinds(pool: &PgPool) -> Result<Vec<Kind>, sqlx::Error> {
        sqlx::query_as::<_, Kind>("SELECT kind, sent_total FROM t ORDER BY kind").fetch_all(pool).await
    }

    /// One declared in an async function, which holds another.
    pub async fn first(pool: &PgPool) -> Result<Option<(Kind, bool)>, sqlx::Error> {
        #[derive(sqlx::FromRow)]
        struct Joined {
            #[sqlx(flatten)]
            row: Kind,
            reopened: Option<bool>,
        }
        let joined: Option<Joined> = sqlx::query_as("SELECT kind, sent_total, reopened FROM t ORDER BY kind LIMIT 1").fetch_optional(pool).await?;
        Ok(joined.map(|j| (j.row, j.reopened.unwrap_or(false))))
    }
}

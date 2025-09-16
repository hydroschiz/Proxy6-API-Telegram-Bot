use std::{path::Path, str::FromStr};
use serde::{Serialize, Deserialize};
use sqlx::{prelude::FromRow, sqlite::{SqliteConnectOptions, SqlitePoolOptions}, Row, SqlitePool};
use tracing::info;

#[derive(Clone)]
pub struct Db {
        pool: SqlitePool,
}

#[derive(Clone, Debug, Serialize, Deserialize, FromRow)]
pub struct User {
        pub id: i64,
        pub username: Option<String>,
        pub api_token: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, FromRow)]
pub struct Admin {
        pub id: i64,
}

impl Db {
        pub async fn new(database_url: &str) -> anyhow::Result<Self> {
                ensure_parent_dir_exists(database_url)?;

                let mut options = SqliteConnectOptions::from_str(database_url)?
                        .create_if_missing(true)
                        .journal_mode(sqlx::sqlite::SqliteJournalMode::Wal);

                let pool = SqlitePoolOptions::new()
                        .max_connections(5)
                        .connect_with(options)
                        .await?;

                let db = Self { pool };
                db.init().await?;
                Ok(db)
        }

        async fn init(&self) -> anyhow::Result<()> {
                info!("DB: initializing");

                // Users
                sqlx::query(
                        r#"
                        CREATE TABLE IF NOT EXISTS users (
                                id INTEGER NOT NULL PRIMARY KEY,
                                username VARCHAR(255),
                                api_token VARCHAR(255)
                        );
                        "#,
                )
                        .execute(&self.pool)
                        .await?;


                // Admins
                sqlx::query(
                        r#"
                        CREATE TABLE IF NOT EXISTS admins (
                                id INTEGER NOT NULL PRIMARY KEY
                        );
                        "#,
                )
                        .execute(&self.pool)
                        .await?;

                Ok(())

                

        }

        pub async fn add_user(
                &self,
                id: i64,
                username: Option<&str>,
                api_token: Option<&str>,
        ) -> anyhow::Result<()> {
                sqlx::query(
                        r#"
                        INSERT INTO users (id, username, api_token)
                        VALUES ($1, $2, $3)
                        ON CONFLICT (id) DO NOTHING
                        "#,
                )
                        .bind(id)
                        .bind(username)
                        .bind(api_token)
                        .execute(&self.pool)
                        .await?;

                Ok(())
        }

        pub async fn update_user(
                &self,
                id: i64,
                username: Option<&str>,
                api_token: Option<&str>,
        ) -> anyhow::Result<()> {
                sqlx::query(
                        r#"
                        UPDATE users
                                SET username = $2,
                                    api_token = $3
                                WHERE id = $1

                        "#,
                )
                        .bind(id)
                        .bind(username)
                        .bind(api_token)
                        .execute(&self.pool)
                        .await?;

                Ok(())
        }

        pub async fn update_user_token(
                &self,
                id: i64,
                api_token: Option<&str>,
        ) -> anyhow::Result<()> {
                sqlx::query(
                        r#"
                        UPDATE users
                                SET api_token = $2
                                WHERE id = $1
                        "#,
                )
                        .bind(id)
                        .bind(api_token)
                        .execute(&self.pool)
                        .await?;

                Ok(())
        }

        pub async fn select_user_by_id(&self, id: i64) -> anyhow::Result<Option<User>> {
                let row = sqlx::query_as::<_, User>(
                        r#"
                        SELECT id, username, api_token
                        FROM users
                        WHERE id = $1
                        "#,
                )
                        .bind(id)
                        .fetch_optional(&self.pool)
                        .await?;
                Ok(row)
        }

        pub async fn select_token_by_user_id(&self, id: i64) -> anyhow::Result<Option<String>> {
                let token_opt: Option<String> = sqlx::query_scalar(
                        r#"
                                SELECT api_token FROM users WHERE id = $1
                        "#
                )
                        .bind(id)
                        .fetch_optional(&self.pool)
                        .await?;

                Ok(token_opt)
        }

        pub async fn select_all_users(&self) -> anyhow::Result<Vec<User>> {
                let rows = sqlx::query_as::<_, User>(
                        r#"
                        SELECT id, username, api_token
                        FROM users
                        "#
                )
                        .fetch_all(&self.pool)
                        .await?;

                Ok(rows)
        }

        pub async fn count_users(&self) -> anyhow::Result<i64> {
                let (cnt,): (i64,) = sqlx::query_as(
                        r#"
                        SELECT COUNT(*) FROM users
                        "#
                )
                        .fetch_one(&self.pool)
                        .await?;

                Ok(cnt)
        }

        pub async fn delete_user_by_id(&self, id: i64) -> anyhow::Result<()> {
                sqlx::query(
                        r#"
                        DELETE FROM users
                        WHERE id = $1
                        "#
                )
                        .bind(id)
                        .execute(&self.pool)
                        .await?;

                Ok(())
        }

        pub async fn delete_all_users(&self) -> anyhow::Result<()> {
                sqlx::query(
                        r#"
                        DELETE FROM users
                        "#
                )
                        .execute(&self.pool)
                        .await?;

                Ok(())
        }


}

fn ensure_parent_dir_exists(database_url: &str) -> anyhow::Result<()> {
        let path = database_url
                .strip_prefix("sqlite://")
                .or_else(|| database_url.strip_prefix("sqlite:"))
                .unwrap_or(database_url);

        let p = Path::new(path);
        
        if let Some(dir) = p.parent() {
                std::fs::create_dir_all(dir)?;
        }

        Ok(())
}
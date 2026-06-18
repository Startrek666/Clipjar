use rusqlite::Connection;

/// 执行数据库迁移 — 创建所有表和索引
pub fn run_migrations(conn: &Connection) -> rusqlite::Result<()> {
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS clipboard_items (
            id           TEXT PRIMARY KEY,
            content_type TEXT NOT NULL,
            text_content TEXT,
            text_preview TEXT,
            image_path   TEXT,
            image_thumb  BLOB,
            content_hash TEXT NOT NULL,
            content_size INTEGER NOT NULL DEFAULT 0,
            is_favorite  INTEGER NOT NULL DEFAULT 0,
            created_at   TEXT NOT NULL,
            source_app   TEXT
        );

        CREATE INDEX IF NOT EXISTS idx_created_at   ON clipboard_items(created_at DESC);
        CREATE INDEX IF NOT EXISTS idx_content_type  ON clipboard_items(content_type);
        CREATE INDEX IF NOT EXISTS idx_is_favorite   ON clipboard_items(is_favorite);
        CREATE INDEX IF NOT EXISTS idx_content_hash  ON clipboard_items(content_hash);

        CREATE TABLE IF NOT EXISTS user_settings (
            key   TEXT PRIMARY KEY,
            value TEXT NOT NULL
        );
        "
    )?;
    Ok(())
}

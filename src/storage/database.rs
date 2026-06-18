use rusqlite::{params, Connection};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use chrono::Local;

use super::models::{ClipboardItem, ContentType, FilterCategory};
use super::migration::run_migrations;

/// 数据库管理器
pub struct Database {
    conn: Mutex<Connection>,
    db_path: PathBuf,
}

impl Database {
    /// 打开或创建数据库
    pub fn open(storage_dir: &Path) -> Result<Self, String> {
        std::fs::create_dir_all(storage_dir).map_err(|e| format!("创建目录失败: {e}"))?;
        let db_path = storage_dir.join("clipjar.db");

        let conn = Connection::open(&db_path)
            .map_err(|e| format!("打开数据库失败: {e}"))?;

        // 性能优化配置
        conn.execute_batch(
            "PRAGMA journal_mode = WAL;
             PRAGMA synchronous = NORMAL;
             PRAGMA cache_size = -8000;
             PRAGMA temp_store = MEMORY;
             PRAGMA mmap_size = 268435456;"
        ).map_err(|e| format!("配置数据库失败: {e}"))?;

        run_migrations(&conn).map_err(|e| format!("迁移失败: {e}"))?;

        Ok(Self {
            conn: Mutex::new(conn),
            db_path,
        })
    }

    /// 插入新记录
    pub fn insert_item(&self, item: &ClipboardItem) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute(
            "INSERT OR IGNORE INTO clipboard_items
             (id, content_type, text_content, text_preview, image_path, image_thumb,
              content_hash, content_size, is_favorite, created_at, source_app)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![
                item.id,
                item.content_type.as_str(),
                item.text_content,
                item.text_preview,
                item.image_path,
                item.image_thumb,
                item.content_hash,
                item.content_size as i64,
                item.is_favorite as i32,
                item.created_at.to_rfc3339(),
                item.source_app,
            ],
        ).map_err(|e| format!("插入失败: {e}"))?;
        Ok(())
    }

    /// 查询记录 (分页)
    pub fn get_items(
        &self,
        filter: &FilterCategory,
        search_query: &str,
        page: u32,
        page_size: u32,
    ) -> Result<Vec<ClipboardItem>, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let offset = page * page_size;

        let (where_clause, search_param) = build_where_clause(filter, search_query);

        let sql = format!(
            "SELECT id, content_type, text_content, text_preview, image_path, image_thumb,
                    content_hash, content_size, is_favorite, created_at, source_app
             FROM clipboard_items
             {where_clause}
             ORDER BY created_at DESC
             LIMIT ?1 OFFSET ?2"
        );

        let mut stmt = conn.prepare(&sql).map_err(|e| format!("查询准备失败: {e}"))?;

        let items = if let Some(ref sq) = search_param {
            stmt.query_map(params![page_size, offset, sq], row_to_item)
        } else {
            stmt.query_map(params![page_size, offset], row_to_item)
        };

        let items = items
            .map_err(|e| format!("查询失败: {e}"))?
            .filter_map(|r| r.ok())
            .collect();

        Ok(items)
    }

    /// 获取记录总数
    pub fn get_item_count(&self, filter: &FilterCategory, search_query: &str) -> u64 {
        let conn = match self.conn.lock() {
            Ok(c) => c,
            Err(_) => return 0,
        };
        let (where_clause, search_param) = build_where_clause(filter, search_query);
        let sql = format!("SELECT COUNT(*) FROM clipboard_items {where_clause}");

        if let Some(ref sq) = search_param {
            conn.query_row(&sql, params![sq], |row| row.get::<_, i64>(0)).unwrap_or(0) as u64
        } else {
            conn.query_row(&sql, [], |row| row.get::<_, i64>(0)).unwrap_or(0) as u64
        }
    }

    /// 切换收藏状态
    pub fn toggle_favorite(&self, id: &str) -> Result<bool, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let current: i32 = conn.query_row(
            "SELECT is_favorite FROM clipboard_items WHERE id = ?1",
            params![id],
            |row| row.get(0),
        ).map_err(|e| format!("查询收藏状态失败: {e}"))?;

        let new_val = if current == 0 { 1 } else { 0 };
        conn.execute(
            "UPDATE clipboard_items SET is_favorite = ?1 WHERE id = ?2",
            params![new_val, id],
        ).map_err(|e| format!("更新收藏失败: {e}"))?;

        Ok(new_val == 1)
    }

    /// 将匹配哈希的条目时间戳刷新为当前时间，使其移到列表顶部。
    /// 返回是否命中了已存在的记录（true = 已置顶刷新，false = 无此内容）。
    pub fn touch_item_by_hash(&self, hash: &str) -> bool {
        let conn = match self.conn.lock() {
            Ok(c) => c,
            Err(_) => return false,
        };
        let now = Local::now().to_rfc3339();
        conn.execute(
            "UPDATE clipboard_items SET created_at = ?1 WHERE content_hash = ?2",
            params![now, hash],
        ).map(|n| n > 0).unwrap_or(false)
    }

    /// 将指定条目的时间戳更新为当前时间，使其移到列表顶部
    pub fn touch_item(&self, id: &str) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let now = Local::now().to_rfc3339();
        conn.execute(
            "UPDATE clipboard_items SET created_at = ?1 WHERE id = ?2",
            params![now, id],
        ).map_err(|e| format!("更新时间戳失败: {e}"))?;
        Ok(())
    }

    /// 更新文本条目的内容（preview 由调用方按 text_preview_length 算好后传入）
    pub fn update_item_text(&self, id: &str, new_text: &str, preview: &str) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute(
            "UPDATE clipboard_items SET text_content = ?1, text_preview = ?2 WHERE id = ?3",
            params![new_text, preview, id],
        ).map_err(|e| format!("更新内容失败: {e}"))?;
        Ok(())
    }

    /// 删除记录
    pub fn delete_item(&self, id: &str) -> Result<Option<String>, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        // 先获取图片路径 (如果有)
        let image_path: Option<String> = conn.query_row(
            "SELECT image_path FROM clipboard_items WHERE id = ?1",
            params![id],
            |row| row.get(0),
        ).unwrap_or(None);

        conn.execute(
            "DELETE FROM clipboard_items WHERE id = ?1",
            params![id],
        ).map_err(|e| format!("删除失败: {e}"))?;

        Ok(image_path)
    }

    /// 清理过期数据
    pub fn cleanup_expired(
        &self,
        max_days: u32,
        max_items: usize,
        max_images: usize,
    ) -> Result<Vec<String>, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let cutoff = Local::now() - chrono::Duration::days(max_days as i64);
        let cutoff_str = cutoff.to_rfc3339();

        // 获取要删除的图片路径（过期 + 非收藏）
        let mut stmt = conn.prepare(
            "SELECT image_path FROM clipboard_items
             WHERE is_favorite = 0 AND created_at < ?1 AND image_path IS NOT NULL"
        ).map_err(|e| e.to_string())?;

        let mut paths: Vec<String> = stmt.query_map(params![cutoff_str], |row| {
            row.get::<_, String>(0)
        }).map_err(|e| e.to_string())?
        .filter_map(|r| r.ok())
        .collect();

        // 删除过期记录 (不删收藏)
        conn.execute(
            "DELETE FROM clipboard_items WHERE is_favorite = 0 AND created_at < ?1",
            params![cutoff_str],
        ).map_err(|e| format!("清理过期数据失败: {e}"))?;

        // 检查总条数是否超限
        let count: i64 = conn.query_row(
            "SELECT COUNT(*) FROM clipboard_items", [], |row| row.get(0)
        ).unwrap_or(0);
        if count > max_items as i64 {
            let excess = count - max_items as i64;
            conn.execute(
                "DELETE FROM clipboard_items WHERE id IN (
                    SELECT id FROM clipboard_items WHERE is_favorite = 0
                    ORDER BY created_at ASC LIMIT ?1
                )",
                params![excess],
            ).map_err(|e| format!("清理超限数据失败: {e}"))?;
        }

        // 单独限制图片数量（不删收藏图片）
        let img_count: i64 = conn.query_row(
            "SELECT COUNT(*) FROM clipboard_items WHERE content_type = 'image'",
            [], |row| row.get(0)
        ).unwrap_or(0);
        if img_count > max_images as i64 {
            let img_excess = img_count - max_images as i64;
            // 先收集要删的图片路径
            let mut del_stmt = conn.prepare(
                "SELECT image_path FROM clipboard_items
                 WHERE content_type = 'image' AND is_favorite = 0
                 ORDER BY created_at ASC LIMIT ?1"
            ).map_err(|e| e.to_string())?;
            let extra_paths: Vec<String> = del_stmt
                .query_map(params![img_excess], |row| row.get::<_, String>(0))
                .map_err(|e| e.to_string())?
                .filter_map(|r| r.ok())
                .collect();
            paths.extend(extra_paths);

            conn.execute(
                "DELETE FROM clipboard_items WHERE id IN (
                    SELECT id FROM clipboard_items
                    WHERE content_type = 'image' AND is_favorite = 0
                    ORDER BY created_at ASC LIMIT ?1
                )",
                params![img_excess],
            ).map_err(|e| format!("清理超额图片失败: {e}"))?;
        }

        Ok(paths)
    }


    /// 获取数据库文件大小
    pub fn get_db_size(&self) -> u64 {
        std::fs::metadata(&self.db_path).map(|m| m.len()).unwrap_or(0)
    }
}

fn build_where_clause(filter: &FilterCategory, search_query: &str) -> (String, Option<String>) {
    let mut conditions = Vec::new();
    let mut search_param = None;

    match filter {
        FilterCategory::All => {}
        FilterCategory::Text => conditions.push("content_type = 'text'".to_string()),
        FilterCategory::Image => conditions.push("content_type = 'image'".to_string()),
        FilterCategory::Favorite => conditions.push("is_favorite = 1".to_string()),
    }

    if !search_query.is_empty() {
        conditions.push("text_content LIKE ?3".to_string());
        search_param = Some(format!("%{search_query}%"));
    }

    let where_clause = if conditions.is_empty() {
        String::new()
    } else {
        format!("WHERE {}", conditions.join(" AND "))
    };

    (where_clause, search_param)
}

fn row_to_item(row: &rusqlite::Row) -> rusqlite::Result<ClipboardItem> {
    let content_type_str: String = row.get(1)?;
    let is_fav: i32 = row.get(8)?;
    let created_str: String = row.get(9)?;

    let created_at = chrono::DateTime::parse_from_rfc3339(&created_str)
        .map(|dt| dt.with_timezone(&Local))
        .unwrap_or_else(|_| Local::now());

    Ok(ClipboardItem {
        id: row.get(0)?,
        content_type: ContentType::from_str(&content_type_str),
        text_content: row.get(2)?,
        text_preview: row.get(3)?,
        image_path: row.get(4)?,
        image_thumb: row.get(5)?,
        content_hash: row.get(6)?,
        content_size: row.get::<_, i64>(7)? as u64,
        is_favorite: is_fav != 0,
        created_at,
        source_app: row.get(10)?,
    })
}

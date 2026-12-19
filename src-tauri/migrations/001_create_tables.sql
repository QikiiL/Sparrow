CREATE TABLE IF NOT EXISTS groups (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    name            TEXT NOT NULL,
    icon            TEXT DEFAULT '📁',
    sort_order      INTEGER DEFAULT 0,
    created_at      TEXT DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS items (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    type            INTEGER NOT NULL,
    content         TEXT,
    content_hash    TEXT NOT NULL,
    file_path       TEXT,
    preview         TEXT,
    copy_count      INTEGER DEFAULT 1,
    is_favorite     INTEGER DEFAULT 0,
    group_id        INTEGER REFERENCES groups(id),
    created_at      TEXT DEFAULT (datetime('now')),
    last_used_at    TEXT DEFAULT (datetime('now'))
);

-- 重复记录合并（含 html_path / rtf_path 的富文本路径合并）由启动迁移
-- lib.rs::run_startup_migrations 在补齐富文本列之后、本迁移建唯一索引之前
-- 通过 dedupe_duplicate_items 完成；这里只保留幂等的建表与唯一索引。
CREATE UNIQUE INDEX IF NOT EXISTS ux_items_content_hash
    ON items(content_hash)
    WHERE content_hash <> '';

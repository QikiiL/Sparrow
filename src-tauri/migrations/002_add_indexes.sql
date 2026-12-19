-- content_hash 去重已在启动迁移中（补齐富文本列之后）完成；
-- 001/002 只负责幂等建索引，旧的非唯一同列索引删除避免重复维护
DROP INDEX IF EXISTS idx_items_content_hash;
CREATE UNIQUE INDEX IF NOT EXISTS ux_items_content_hash ON items(content_hash) WHERE content_hash <> '';
CREATE INDEX IF NOT EXISTS idx_items_type ON items(type);
CREATE INDEX IF NOT EXISTS idx_items_group_id ON items(group_id);
CREATE INDEX IF NOT EXISTS idx_items_created_at ON items(created_at);
CREATE INDEX IF NOT EXISTS idx_items_hash_created ON items(content_hash, created_at);

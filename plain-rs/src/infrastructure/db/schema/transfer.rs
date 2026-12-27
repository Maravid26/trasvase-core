use plain_libs::rusqlite::Connection;

pub(crate) fn init(conn: &Connection) -> plain_libs::rusqlite::Result<()> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS transfers (
    id TEXT NOT NULL PRIMARY KEY CHECK(length(id)>0),
    direction TEXT NOT NULL CHECK(direction IN ('SENT','RECEIVED')),
    device_id TEXT NOT NULL,
    device_name TEXT NOT NULL,
    name TEXT NOT NULL,
    file_count INTEGER NOT NULL CHECK(file_count>=0),
    failed_count INTEGER NOT NULL CHECK(failed_count>=0),
    size_bytes INTEGER NOT NULL CHECK(size_bytes>=0),
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_transfers_updated_at ON transfers(updated_at);",
    )
}

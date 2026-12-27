use crate::features::transfers::{Direction, Transfer};
use crate::infrastructure::db::Db;
use plain_libs::rusqlite::{OptionalExtension, params};

const KEEP_DAYS: &str = "-90 days";
const ISO: &str = "%Y-%m-%dT%H:%M:%fZ";

impl Db {
    /// Files moved with the same device less than a minute apart share one row.
    /// `started_at` and `now` are ISO 8601 UTC instants.
    pub fn transfer_add(
        &self,
        item: &Transfer,
        started_at: &str,
        now: &str,
    ) -> plain_libs::rusqlite::Result<()> {
        self.with_conn(|conn| {
            conn.execute(
                "DELETE FROM transfers WHERE updated_at<strftime(?1,?2,?3)",
                params![ISO, now, KEEP_DAYS],
            )?;
            let open: Option<String> = conn
                .query_row(
                    "SELECT id FROM transfers WHERE direction=?1 AND device_id=?2 AND updated_at>=strftime(?3,?4,'-60 seconds') ORDER BY updated_at DESC LIMIT 1",
                    params![item.direction.as_str(), item.device_id, ISO, started_at],
                    |row| row.get(0),
                )
                .optional()?;
            if let Some(id) = open {
                conn.execute(
                    "UPDATE transfers SET file_count=file_count+?2,failed_count=failed_count+?3,size_bytes=size_bytes+?4,updated_at=?5 WHERE id=?1",
                    params![id, item.file_count, item.failed_count, item.size_bytes, now],
                )
            } else {
                conn.execute(
                    "INSERT INTO transfers(id,direction,device_id,device_name,name,file_count,failed_count,size_bytes,created_at,updated_at) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)",
                    params![crate::features::record_id::generate(), item.direction.as_str(), item.device_id, item.device_name, item.name, item.file_count, item.failed_count, item.size_bytes, started_at, now],
                )
            }
        })?;
        Ok(())
    }

    pub fn transfers(
        &self,
        offset: i64,
        limit: i64,
        now: &str,
    ) -> plain_libs::rusqlite::Result<Vec<Transfer>> {
        self.with_conn(|conn| {
            conn.prepare("SELECT id,direction,device_id,device_name,name,file_count,failed_count,size_bytes,created_at,updated_at FROM transfers WHERE updated_at>=strftime(?1,?2,?3) ORDER BY updated_at DESC,id DESC LIMIT ?4 OFFSET ?5")?
                .query_map(params![ISO, now, KEEP_DAYS, limit, offset], |row| {
                    Ok(Transfer {
                        id: row.get(0)?,
                        direction: if row.get::<_, String>(1)? == Direction::Sent.as_str() {
                            Direction::Sent
                        } else {
                            Direction::Received
                        },
                        device_id: row.get(2)?,
                        device_name: row.get(3)?,
                        name: row.get(4)?,
                        file_count: row.get(5)?,
                        failed_count: row.get(6)?,
                        size_bytes: row.get(7)?,
                        created_at: row.get(8)?,
                        updated_at: row.get(9)?,
                    })
                })?
                .collect()
        })
    }

    pub fn transfers_clear(&self) -> plain_libs::rusqlite::Result<()> {
        self.with_conn(|conn| conn.execute("DELETE FROM transfers", []))?;
        Ok(())
    }
}

#[cfg(test)]
#[path = "../../../../../tests/plain-rs/unit/infrastructure/db/repositories/transfer.rs"]
mod tests;

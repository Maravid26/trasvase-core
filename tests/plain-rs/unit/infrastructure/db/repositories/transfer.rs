use super::*;

fn item(device_id: &str, failed_count: i64) -> Transfer {
    Transfer {
        id: String::new(),
        direction: Direction::Received,
        device_id: device_id.into(),
        device_name: "PC".into(),
        name: "photo.jpg".into(),
        file_count: 1,
        failed_count,
        size_bytes: 10,
        created_at: String::new(),
        updated_at: String::new(),
    }
}

#[test]
fn consecutive_files_share_a_line_and_old_lines_expire() {
    let db = Db::open(std::path::Path::new(":memory:")).unwrap();
    let add = |item: &Transfer, start: &str, end: &str| db.transfer_add(item, start, end).unwrap();
    add(&item("pc", 0), "2026-01-01T10:00:00.000Z", "2026-01-01T10:00:01.000Z");
    // A long file that began right after the previous one stays in the same batch.
    add(&item("pc", 1), "2026-01-01T10:00:30.000Z", "2026-01-01T10:20:00.000Z");
    add(&item("other", 0), "2026-01-01T10:20:00.000Z", "2026-01-01T10:20:01.000Z");
    add(&item("pc", 0), "2026-01-01T10:21:01.000Z", "2026-01-01T10:21:02.000Z");

    let rows = db.transfers(0, 10, "2026-01-02T00:00:00.000Z").unwrap();
    let counts = rows.iter().map(|row| (row.device_id.as_str(), row.file_count, row.failed_count, row.size_bytes)).collect::<Vec<_>>();
    assert_eq!(counts, [("pc", 1, 0, 10), ("other", 1, 0, 10), ("pc", 2, 1, 20)]);
    assert_eq!(db.transfers(1, 1, "2026-01-02T00:00:00.000Z").unwrap().len(), 1);

    assert!(db.transfers(0, 10, "2026-04-02T00:00:00.000Z").unwrap().is_empty());
    add(&item("pc", 0), "2026-04-02T00:00:00.000Z", "2026-04-02T00:00:01.000Z");
    assert_eq!(db.transfers(0, 10, "2026-01-02T00:00:00.000Z").unwrap().len(), 1);
    db.transfers_clear().unwrap();
    assert!(db.transfers(0, 10, "2026-04-02T00:00:00.000Z").unwrap().is_empty());
}

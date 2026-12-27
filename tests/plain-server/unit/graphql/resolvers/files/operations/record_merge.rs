use super::*;

#[tokio::test]
async fn merged_and_failed_uploads_reach_the_history_and_canceled_ones_do_not() {
    let directory = plain_libs::temporary::tempdir().unwrap();
    let core = crate::server::ContentServer::open(directory.path()).unwrap();
    let state = core.runtime_state();
    let client = plain_rs::features::services::sessions::create(&state, "My PC".into()).unwrap().client_id;
    let base = directory.path().join("chunks");
    let store = plain_rs::features::files::app_files::FileStore::new(
        state.db.clone(),
        directory.path().to_owned(),
    );
    let runtime = Arc::new(plain_rs::features::files::uploads::Runtime::default());
    for (id, size) in [("good", 3), ("bad", 9)] {
        plain_rs::features::files::uploads::save_chunk(&base, id, 0, b"abc").await.unwrap();
        let results = state.events.subscribe();
        runtime
            .start(
                store.clone(),
                base.clone(),
                id.into(),
                1,
                size,
                plain_rs::features::files::uploads::Kind::File {
                    path: directory.path().join(id),
                    replace: true,
                },
                state.events.clone(),
            )
            .await
            .unwrap();
        record_merge(state.clone(), client.clone(), id.into(), std::time::SystemTime::now(), (runtime.clone(), id.into()), results).await;
    }
    record_merge(state.clone(), client, "canceled".into(), std::time::SystemTime::now(), (runtime, "canceled".into()), state.events.subscribe()).await;

    let rows = state.db.transfers(0, 10, &plain_libs::utils::dbtime::now_iso()).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!((rows[0].file_count, rows[0].failed_count, rows[0].size_bytes), (2, 1, 3));
}

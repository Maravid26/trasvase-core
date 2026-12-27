use super::*;
use plain_libs::axum::body::Bytes;

fn state() -> (plain_libs::temporary::TempDir, crate::server::ContentServer, String) {
    let directory = plain_libs::temporary::tempdir().unwrap();
    let core = crate::server::ContentServer::open(directory.path()).unwrap();
    let session = plain_rs::features::services::sessions::create(&core.runtime_state(), "My PC".into()).unwrap();
    (directory, core, session.client_id)
}

fn download(range: Option<&str>) -> Response {
    let mut response = Response::new(Body::from_stream(futures_util::stream::iter(
        [Bytes::from_static(b"01234"), Bytes::from_static(b"56789")].map(Ok::<_, std::io::Error>),
    )));
    let headers = response.headers_mut();
    headers.insert(header::CONTENT_LENGTH, 10.into());
    headers.insert(
        header::CONTENT_DISPOSITION,
        "attachment;filename=\"a%20b.txt\";filename*=utf-8''a%20b.txt".parse().unwrap(),
    );
    if let Some(range) = range {
        headers.insert(header::CONTENT_RANGE, range.parse().unwrap());
        *response.status_mut() = StatusCode::PARTIAL_CONTENT;
    }
    response
}

#[tokio::test]
async fn finished_and_interrupted_downloads_share_a_line_and_the_phone_itself_is_ignored() {
    let (_directory, core, client) = state();
    let state = core.runtime_state();
    let device = Some(client);
    let rows = || state.db.transfers(0, 10, &plain_libs::utils::dbtime::now_iso()).unwrap();

    drop(track(&state, download(None), device.clone()));
    track(&state, download(None), state.native_client_id().ok()).into_body().into_data_stream().count().await;
    track(&state, download(Some("bytes 0-9/90")), device.clone()).into_body().into_data_stream().count().await;
    assert!(rows().is_empty());

    assert_eq!(track(&state, download(None), device.clone()).into_body().into_data_stream().count().await, 2);
    let mut interrupted = track(&state, download(None), device.clone()).into_body().into_data_stream();
    interrupted.next().await.unwrap().unwrap();
    drop(interrupted);
    track(&state, download(Some("bytes 80-89/90")), device).into_body().into_data_stream().count().await;

    let rows = rows();
    assert_eq!(rows.len(), 1);
    assert_eq!((rows[0].device_name.as_str(), rows[0].name.as_str()), ("My PC", "a b.txt"));
    assert_eq!((rows[0].file_count, rows[0].failed_count, rows[0].size_bytes), (3, 1, 100));
}

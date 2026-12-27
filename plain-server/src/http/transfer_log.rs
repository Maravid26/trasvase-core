use crate::server::ServerState;
use futures_util::StreamExt;
use plain_libs::axum::{
    body::Body,
    http::{StatusCode, header},
    response::Response,
};
use plain_rs::features::services::transfers::Pending;
use plain_rs::features::transfers::Direction;

/// Records a download in the history once its last byte is handed to the network.
pub(super) fn track(state: &ServerState, response: Response, device: Option<String>) -> Response {
    let Some(device) = device else {
        return response;
    };
    let headers = response.headers();
    let text = |name| headers.get(name).and_then(|value| value.to_str().ok());
    let Some(length) = text(header::CONTENT_LENGTH).and_then(|value| value.parse::<u64>().ok())
    else {
        return response;
    };
    let size = match response.status() {
        StatusCode::OK => length,
        // Only the part that reaches the end of the file closes a download.
        StatusCode::PARTIAL_CONTENT => {
            let Some((end, size)) = text(header::CONTENT_RANGE)
                .and_then(|value| value.rsplit_once('-')?.1.split_once('/'))
                .and_then(|(end, size)| Some((end.parse::<u64>().ok()?, size.parse::<u64>().ok()?)))
            else {
                return response;
            };
            if end + 1 != size {
                return response;
            }
            size
        }
        _ => return response,
    };
    let name = text(header::CONTENT_DISPOSITION)
        .and_then(|value| value.split_once("filename*=utf-8''"))
        .map(|(_, name)| plain_libs::utils::query::percent_decode(name))
        .unwrap_or_default();
    let (parts, body) = response.into_parts();
    let state = state.clone();
    // Nothing is recorded until the body is read, so HEAD requests leave no trace.
    let start = move || Pending::new(&state, Direction::Sent, &device, &name);
    let stream = futures_util::stream::unfold(
        (body.into_data_stream(), Err(start), 0u64),
        move |(mut body, pending, sent)| async move {
            let pending = match pending {
                Ok(pending) => pending,
                Err(start) => Some(start()),
            };
            let chunk = body.next().await;
            let sent = sent + chunk.as_ref().and_then(|c| c.as_ref().ok()).map_or(0, |c| c.len() as u64);
            let pending = match pending {
                Some(pending) if sent == length && !matches!(chunk, Some(Err(_))) => {
                    pending.complete(size);
                    None
                }
                pending => pending,
            };
            chunk.map(|chunk| (chunk, (body, Ok(pending), sent)))
        },
    );
    Response::from_parts(parts, Body::from_stream(stream))
}

#[cfg(test)]
#[path = "../../../tests/plain-server/unit/http/transfer_log.rs"]
mod tests;

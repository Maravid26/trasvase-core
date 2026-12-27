//! History of files exchanged with other devices.
use crate::features::files::resource_link::{self, Scope};
use crate::features::transfers::{Direction, Transfer};
use crate::runtime::Runtime;
use plain_libs::utils::dbtime::now_iso;

/// The device behind a resource link: a web session, a paired device or a share link.
/// `client` is the `c-id` header, which paired devices send with their own identity.
pub fn link_device(state: &Runtime, link: &str, client: &str) -> Option<String> {
    match resource_link::parse(link).ok()?.0 {
        Scope::Session(id) if state.native_client_id().is_ok_and(|native| native == id) => {
            Some(client.to_owned())
        }
        Scope::Session(id) => Some(id),
        Scope::Share(id) => Some(format!("share:{id}")),
    }
}

/// `None` for the phone itself: its own reads and writes are not transfers.
fn device_name(state: &Runtime, id: &str) -> Option<String> {
    if id.is_empty() || state.native_client_id().is_ok_and(|native| native == id) {
        return None;
    }
    if id.starts_with("share:") {
        return Some(String::new());
    }
    if let Ok(Some(session)) = state.db.session_get(id) {
        return Some(session.name);
    }
    state.db.get_peer_by_id(id).map(|peer| peer.name)
}

#[allow(clippy::too_many_arguments)]
pub fn record(
    state: &Runtime,
    direction: Direction,
    device_id: &str,
    name: &str,
    file_count: i64,
    failed_count: i64,
    size_bytes: i64,
    started_at: &str,
) {
    let Some(device_name) = device_name(state, device_id) else {
        return;
    };
    let item = Transfer {
        id: String::new(),
        direction,
        device_id: device_id.to_owned(),
        device_name,
        name: name.to_owned(),
        file_count,
        failed_count,
        size_bytes,
        created_at: String::new(),
        updated_at: String::new(),
    };
    if let Err(error) = state.db.transfer_add(&item, started_at, &now_iso()) {
        log::error!("Transfer history write failed: {error}");
    }
}

/// One file on its way. Dropping it records a failure unless `complete` ran first.
pub struct Pending {
    state: Runtime,
    direction: Direction,
    device_id: String,
    name: String,
    started_at: String,
    size_bytes: Option<i64>,
}

impl Pending {
    pub fn new(state: &Runtime, direction: Direction, device_id: &str, name: &str) -> Self {
        Self {
            state: state.clone(),
            direction,
            device_id: device_id.to_owned(),
            name: name.to_owned(),
            started_at: now_iso(),
            size_bytes: None,
        }
    }

    pub fn complete(mut self, size_bytes: u64) {
        self.size_bytes = Some(i64::try_from(size_bytes).unwrap_or(i64::MAX));
    }
}

impl Drop for Pending {
    fn drop(&mut self) {
        record(
            &self.state,
            self.direction,
            &self.device_id,
            &self.name,
            1,
            i64::from(self.size_bytes.is_none()),
            self.size_bytes.unwrap_or_default(),
            &self.started_at,
        );
    }
}

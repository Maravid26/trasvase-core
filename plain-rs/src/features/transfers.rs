#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "graphql", derive(plain_graphql::Enum))]
#[cfg_attr(feature = "graphql", graphql(name = "TransferDirection", rename_items = "SCREAMING_SNAKE_CASE"))]
pub enum Direction {
    Sent,
    Received,
}

impl Direction {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Sent => "SENT",
            Self::Received => "RECEIVED",
        }
    }
}

/// One history line. `name` is the first file; `size_bytes` counts only what arrived.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Transfer {
    pub id: String,
    pub direction: Direction,
    pub device_id: String,
    pub device_name: String,
    pub name: String,
    pub file_count: i64,
    pub failed_count: i64,
    pub size_bytes: i64,
    pub created_at: String,
    pub updated_at: String,
}

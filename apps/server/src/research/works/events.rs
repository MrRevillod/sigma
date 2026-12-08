use serde::{Deserialize, Serialize};
use sword::events::*;

#[derive(Serialize, Deserialize)]
#[event(key = "works.sync-requested")]
pub struct SyncWorksRequest {
	pub user_email: String,
}

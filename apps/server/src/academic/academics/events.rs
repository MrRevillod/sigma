use serde::{Deserialize, Serialize};
use sword::events::*;

#[derive(Serialize, Deserialize)]
#[event(key = "academic.events.update-academic-form")]
pub struct UpdateAcademicFormEvent {
	pub academic_name: String,
	pub academic_email: String,
	pub form_url: String,
}

#[derive(Serialize, Deserialize)]
#[event(key = "academic.events.send-edit-codes")]
pub struct SendEditCodesEvent {
	pub academic_name: String,
	pub academic_email: String,
	pub codes: Vec<String>,
}

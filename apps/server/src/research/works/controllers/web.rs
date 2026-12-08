use crate::academic::AcademicId;
use crate::auth::{SessionCheck, UsersRepository};
use crate::research::*;
use crate::shared::RequestExt;

use std::sync::Arc;
use sword::events::{EventPublish, MemoryEventPublisher};
use sword::prelude::*;
use sword::web::*;
use uuid::Uuid;

#[controller(kind = ControllerKind::Web, path = "/works")]
pub struct WorksController {
	works: Arc<WorksService>,
	works_import: Arc<WorksImportService>,
	events: Arc<MemoryEventPublisher>,
	users_repo: Arc<UsersRepository>,
}

impl WorksController {
	#[post("/sync/{id}")]
	#[interceptor(SessionCheck)]
	pub async fn sync_works(&self, req: Request) -> WebResult<SyncResultView> {
		let academic_id = req.param::<AcademicId>("id")?;
		Ok(self.works_import.sync_works(academic_id).await?)
	}

	#[post("/sync-all")]
	#[interceptor(SessionCheck)]
	pub async fn sync_all_works(&self, req: Request) -> WebResult<JsonResponse> {
		let claims = req.claims().ok_or_else(JsonResponse::Unauthorized)?;
		let user = self
			.users_repo
			.find_by_id(&claims.user_id)
			.await?
			.ok_or_else(JsonResponse::Unauthorized)?;

		self.events
			.publish(SyncWorksRequest {
				user_email: user.email,
			})
			.await
			.ok();

		Ok(JsonResponse::Accepted().message("Sincronización iniciada"))
	}

	#[get("/")]
	pub async fn list_works(&self, req: Request) -> WebResult<Vec<WorkView>> {
		let query = req.query_validator::<GetWorksQuery>()?;
		Ok(self.works.list(&query.unwrap_or_default()).await?)
	}

	#[get("/academic/{id}")]
	pub async fn list_works_by_academic(&self, req: Request) -> WebResult<Vec<WorkView>> {
		let academic_id = req.param::<Uuid>("id")?;
		let mut query = req.query_validator::<GetWorksQuery>()?.unwrap_or_default();

		query.academic_id = Some(academic_id);

		Ok(self.works.list(&query).await?)
	}

	#[get("/{id}")]
	pub async fn get_work(&self, req: Request) -> WebResult<WorkView> {
		let work_id = req.param::<WorkId>("id")?;
		Ok(self.works.find_by_id(work_id).await?)
	}

	#[put("/{id}/overrides")]
	#[interceptor(SessionCheck)]
	pub async fn update_work_overrides(&self, req: Request) -> WebResult<JsonResponse> {
		let work_id = req.param::<WorkId>("id")?;
		let input = req.body_validator::<WorkOverridesInput>()?;
		self.works.update_overrides(work_id, input).await?;
		Ok(JsonResponse::Ok().message("Overrides actualizados"))
	}

	#[put("/{id}/authorships/{orcid}/affiliations")]
	#[interceptor(SessionCheck)]
	pub async fn update_authorship_affiliations(&self, req: Request) -> WebResult<JsonResponse> {
		let work_id = req.param::<WorkId>("id")?;
		let orcid = req.param::<String>("orcid")?;
		let input = req.body_validator::<AuthorshipAffiliationsInput>()?;
		self.works
			.update_authorship_affiliations(work_id, orcid, input.affiliations)
			.await?;
		Ok(JsonResponse::Ok().message("Afiliaciones actualizadas"))
	}

	#[delete("/{id}/overrides")]
	#[interceptor(SessionCheck)]
	pub async fn clear_work_overrides(&self, req: Request) -> WebResult<JsonResponse> {
		let work_id = req.param::<WorkId>("id")?;
		self.works.clear_overrides(work_id).await?;
		Ok(JsonResponse::Ok().message("Overrides eliminados"))
	}
}

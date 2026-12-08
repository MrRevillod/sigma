mod academic;
mod auth;
mod config;
mod research;
mod shared;
mod university;

use sword::prelude::*;

#[tokio::main]
async fn main() -> Result<(), Error> {
	let application = Application::builder()?
		.with_module::<shared::SharedModule>()
		.with_module::<university::UniversityModule>()
		.with_module::<academic::AcademicModule>()
		.with_module::<auth::AuthModule>()
		.with_module::<config::ConfigModule>()
		.with_module::<research::ResearchModule>()
		.build()?;

	application.run().await
}

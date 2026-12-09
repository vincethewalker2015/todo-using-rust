use crate::models::tasks::Entity;
use loco_rs::prelude::*;

#[debug_handler]
async fn index(State(ctx): State<AppContext>) -> Result<Response> {
    let tasks = Entity::find().all(&ctx.db).await?;

    format::json(tasks)
}

pub fn routes() -> Routes {
    Routes::new().prefix("tasks").add("/", get(index))
}

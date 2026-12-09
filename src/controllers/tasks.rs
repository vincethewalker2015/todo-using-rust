use loco_rs::prelude::*;
use crate::models::tasks::Entity;

#[debug_handler]
async fn index(State(ctx): State<AppContext>) -> Result<Response> {
    let tasks = Entity::find().all(&ctx.db).await?;

    format::json(tasks)
}

pub fn routes() -> Routes {
    Routes::new()
        .prefix("tasks")
        .add("/", get(index))
}

use crate::models::tasks::{ActiveModel, Entity};
use axum::response::Redirect;
use axum::Form;
use loco_rs::prelude::*;
use sea_orm::DbErr;
use serde::Deserialize;

#[derive(Deserialize)]
pub struct CreateTaskParams {
    pub title: String,
    pub description: Option<String>,
}

#[debug_handler]
async fn index(
    State(ctx): State<AppContext>,
    ViewEngine(v): ViewEngine<TeraView>,
) -> Result<Response> {
    let tasks = Entity::find().all(&ctx.db).await?;

    format::render().view(&v, "tasks/index.html", data!({"tasks": tasks}))
}

#[debug_handler]
async fn create(
    State(ctx): State<AppContext>,
    ViewEngine(v): ViewEngine<TeraView>,
    Form(params): Form<CreateTaskParams>,
) -> Result<Response> {
    match ActiveModel::create(&ctx.db, params.title.clone(), params.description.clone()).await {
        Ok(_) => Ok(Redirect::to("/tasks").into_response()),

        Err(DbErr::Custom(message)) => {
            let tasks = Entity::find().all(&ctx.db).await?;

            let mut response = format::render().view(
                &v,
                "tasks/index.html",
                data!({
                    "tasks": tasks,
                    "error": message,
                    "title": params.title,
                    "description": params.description
                }),
            )?;

            *response.status_mut() = axum::http::StatusCode::UNPROCESSABLE_ENTITY;

            Ok(response)
        }

        Err(error) => Err(error.into()),
    }
}

pub fn routes() -> Routes {
    Routes::new()
        .prefix("tasks")
        .add("/", get(index).post(create))
}

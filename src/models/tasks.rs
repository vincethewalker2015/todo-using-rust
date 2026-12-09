pub use super::_entities::tasks::{ActiveModel, Entity, Model};
use sea_orm::entity::prelude::*;
pub type Tasks = Entity;
use sea_orm::Set;

#[async_trait::async_trait]
impl ActiveModelBehavior for ActiveModel {
    async fn before_save<C>(self, _db: &C, insert: bool) -> std::result::Result<Self, DbErr>
    where
        C: ConnectionTrait,
    {
        if !insert && self.updated_at.is_unchanged() {
            let mut this = self;
            this.updated_at = sea_orm::ActiveValue::Set(chrono::Utc::now().into());
            Ok(this)
        } else {
            Ok(self)
        }
    }
}

// implement your read-oriented logic here
impl Model {}

// implement your write-oriented logic here
impl ActiveModel {
    /// Creates a new incomplete task.
    ///
    /// # Errors
    ///
    /// Returns a database error if the task cannot be inserted.
    pub async fn create(
        db: &DatabaseConnection,
        title: String,
        description: Option<String>,
    ) -> Result<Model, DbErr> {
        let task = Self {
            title: Set(title),
            description: Set(description),
            completed: Set(false),
            ..Default::default()
        };

        task.insert(db).await
    }
}

// implement your custom finders, selectors oriented logic here
impl Entity {}

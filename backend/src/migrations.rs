use sea_orm_migration::prelude::*;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        // Explicit and ordered. New versions are registered here, never discovered.
        vec![Box::new(V01), Box::new(V02), Box::new(V03)]
    }
}

struct V03;
impl MigrationName for V03 {
    fn name(&self) -> &str {
        "v03-game-results"
    }
}
#[async_trait::async_trait]
impl MigrationTrait for V03 {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(include_str!("../migrations/v03-game-results.sql"))
            .await?;
        Ok(())
    }
    async fn down(&self, _manager: &SchemaManager) -> Result<(), DbErr> {
        Err(DbErr::Custom(
            "Forward-only migration; restore a backup to roll back".into(),
        ))
    }
}

struct V02;
impl MigrationName for V02 {
    fn name(&self) -> &str {
        "v02-moderator-links"
    }
}
#[async_trait::async_trait]
impl MigrationTrait for V02 {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(include_str!("../migrations/v02-moderator-links.sql"))
            .await?;
        Ok(())
    }
    async fn down(&self, _manager: &SchemaManager) -> Result<(), DbErr> {
        Err(DbErr::Custom(
            "Forward-only migration; restore a backup to roll back".into(),
        ))
    }
}

struct V01;
impl MigrationName for V01 {
    fn name(&self) -> &str {
        "v01-initial-table-structure"
    }
}
#[async_trait::async_trait]
impl MigrationTrait for V01 {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(include_str!(
                "../migrations/v01-initial-table-structure.sql"
            ))
            .await?;
        Ok(())
    }
    async fn down(&self, _manager: &SchemaManager) -> Result<(), DbErr> {
        Err(DbErr::Custom(
            "Forward-only migration; restore a backup to roll back".into(),
        ))
    }
}

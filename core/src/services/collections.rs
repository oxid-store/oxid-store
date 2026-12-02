use chrono::Utc;
use loco_rs::prelude::*;
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter, QueryOrder, Set};
use serde::Deserialize;
use uuid::Uuid;

use crate::{models::collections, services::catalog};

#[derive(Clone, Debug, Deserialize)]
pub struct CreateCollectionInput {
    pub name: String,
    pub slug: Option<String>,
    pub description: Option<String>,
    pub position: Option<i32>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct UpdateCollectionInput {
    pub name: Option<String>,
    pub slug: Option<String>,
    pub description: Option<String>,
    pub position: Option<i32>,
}

pub async fn list_collections(ctx: &AppContext) -> Result<Vec<collections::Model>> {
    let items = collections::Entity::find()
        .order_by_asc(collections::Column::Position)
        .order_by_asc(collections::Column::Name)
        .all(&ctx.db)
        .await?;
    Ok(items)
}

pub async fn create_collection(
    ctx: &AppContext,
    input: CreateCollectionInput,
) -> Result<collections::Model> {
    let name = input.name.trim().to_string();
    if name.is_empty() {
        return Err(Error::BadRequest("name is required".to_string()));
    }

    let slug = match input.slug {
        Some(raw) if !raw.trim().is_empty() => catalog::slugify(&raw),
        _ => catalog::slugify(&name),
    };
    if slug.is_empty() {
        return Err(Error::BadRequest("invalid slug".to_string()));
    }

    if collections::Entity::find()
        .filter(collections::Column::Slug.eq(&slug))
        .one(&ctx.db)
        .await?
        .is_some()
    {
        return Err(Error::BadRequest(format!("collection slug '{slug}' already exists")));
    }

    let now = Utc::now().fixed_offset();
    let created = collections::ActiveModel {
        id: Set(Uuid::new_v4()),
        name: Set(name),
        slug: Set(slug),
        description: Set(input.description),
        position: Set(input.position.unwrap_or(0)),
        created_at: Set(now),
        updated_at: Set(now),
    }
    .insert(&ctx.db)
    .await?;

    Ok(created)
}

pub async fn update_collection(
    ctx: &AppContext,
    id: Uuid,
    input: UpdateCollectionInput,
) -> Result<collections::Model> {
    let existing = collections::Entity::find_by_id(id)
        .one(&ctx.db)
        .await?
        .ok_or_else(|| Error::NotFound)?;

    let mut active: collections::ActiveModel = existing.into();

    if let Some(name) = input.name {
        let trimmed = name.trim().to_string();
        if trimmed.is_empty() {
            return Err(Error::BadRequest("name cannot be empty".to_string()));
        }
        active.name = Set(trimmed);
    }

    if let Some(raw_slug) = input.slug {
        let slug = catalog::slugify(&raw_slug);
        if slug.is_empty() {
            return Err(Error::BadRequest("slug cannot be empty".to_string()));
        }
        if collections::Entity::find()
            .filter(collections::Column::Slug.eq(&slug))
            .filter(collections::Column::Id.ne(id))
            .one(&ctx.db)
            .await?
            .is_some()
        {
            return Err(Error::BadRequest(format!("collection slug '{slug}' already exists")));
        }
        active.slug = Set(slug);
    }

    if let Some(desc) = input.description {
        active.description = Set(Some(desc));
    }
    if let Some(pos) = input.position {
        active.position = Set(pos);
    }

    active.updated_at = Set(Utc::now().fixed_offset());
    let updated = active.update(&ctx.db).await?;
    Ok(updated)
}

pub async fn delete_collection(ctx: &AppContext, id: Uuid) -> Result<()> {
    let res = collections::Entity::delete_by_id(id).exec(&ctx.db).await?;
    if res.rows_affected == 0 {
        return Err(Error::NotFound);
    }
    Ok(())
}

use std::collections::HashSet;

use anyhow::{bail, Result};
use serde::Serialize;
use sqlx::FromRow;

use super::Pool;

pub const ENTRY_TYPE_PLANNED: &str = "Planned";
pub const ENTRY_TYPE_PREREQUISITE: &str = "Prerequisite";

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct SkillPlan {
    pub plan_id: i64,
    pub name: String,
    pub description: Option<String>,
    pub auto_prerequisites: i64,
    pub created_at: i64,
    pub updated_at: i64,
    pub group_id: Option<i64>,
    pub sort_order: i64,
    pub parent_plan_id: Option<i64>,
    pub parent_sort_order: i64,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct SkillPlanEntry {
    pub entry_id: i64,
    pub plan_id: i64,
    pub skill_type_id: i64,
    pub planned_level: i64,
    pub sort_order: i64,
    pub entry_type: String,
    pub notes: Option<String>,
}

pub async fn create_skill_plan(
    pool: &Pool,
    name: &str,
    description: Option<&str>,
    auto_prerequisites: bool,
    group_id: Option<i64>,
) -> Result<i64> {
    let now = chrono::Utc::now().timestamp();

    // Place the new plan at the end of its target folder (NULL = root). Sibling
    // sort_order is shared between subfolders and plans under the same parent, so
    // take the max across both tables.
    let sort_order: i64 = match group_id {
        Some(gid) => {
            sqlx::query_scalar(
                "SELECT COALESCE(MAX(so), -1) + 1 FROM (
                     SELECT sort_order AS so FROM skill_plans WHERE group_id = ?
                     UNION ALL
                     SELECT sort_order AS so FROM plan_groups WHERE parent_group_id = ?
                 )",
            )
            .bind(gid)
            .bind(gid)
            .fetch_one(pool)
            .await?
        }
        None => {
            sqlx::query_scalar(
                "SELECT COALESCE(MAX(so), -1) + 1 FROM (
                     SELECT sort_order AS so FROM skill_plans WHERE group_id IS NULL
                     UNION ALL
                     SELECT sort_order AS so FROM plan_groups WHERE parent_group_id IS NULL
                 )",
            )
            .fetch_one(pool)
            .await?
        }
    };

    let result = sqlx::query(
        "INSERT INTO skill_plans (name, description, auto_prerequisites, created_at, updated_at, group_id, sort_order) VALUES (?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(name)
    .bind(description)
    .bind(if auto_prerequisites { 1 } else { 0 })
    .bind(now)
    .bind(now)
    .bind(group_id)
    .bind(sort_order)
    .execute(pool)
    .await?;

    let plan_id = result.last_insert_rowid();

    Ok(plan_id)
}

pub async fn get_all_skill_plans(pool: &Pool) -> Result<Vec<SkillPlan>> {
    let plans = sqlx::query_as::<_, SkillPlan>(
        "SELECT plan_id, name, description, auto_prerequisites, created_at, updated_at, group_id, sort_order, parent_plan_id, parent_sort_order
         FROM skill_plans
         ORDER BY COALESCE(group_id, -1), sort_order, plan_id",
    )
    .fetch_all(pool)
    .await?;

    Ok(plans)
}

pub async fn get_skill_plan<'a, E>(executor: E, plan_id: i64) -> Result<Option<SkillPlan>>
where
    E: sqlx::Executor<'a, Database = sqlx::Sqlite>,
{
    let plan = sqlx::query_as::<_, SkillPlan>(
        "SELECT plan_id, name, description, auto_prerequisites, created_at, updated_at, group_id, sort_order, parent_plan_id, parent_sort_order
         FROM skill_plans WHERE plan_id = ?",
    )
    .bind(plan_id)
    .fetch_optional(executor)
    .await?;

    Ok(plan)
}

pub async fn update_skill_plan(
    pool: &Pool,
    plan_id: i64,
    name: &str,
    description: Option<&str>,
    auto_prerequisites: bool,
) -> Result<()> {
    let now = chrono::Utc::now().timestamp();
    sqlx::query(
        "UPDATE skill_plans SET name = ?, description = ?, auto_prerequisites = ?, updated_at = ? WHERE plan_id = ?",
    )
    .bind(name)
    .bind(description)
    .bind(if auto_prerequisites { 1 } else { 0 })
    .bind(now)
    .bind(plan_id)
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn delete_skill_plan(pool: &Pool, plan_id: i64) -> Result<()> {
    sqlx::query("DELETE FROM skill_plans WHERE plan_id = ?")
        .bind(plan_id)
        .execute(pool)
        .await?;

    Ok(())
}

pub async fn get_plan_entries<'a, E>(executor: E, plan_id: i64) -> Result<Vec<SkillPlanEntry>>
where
    E: sqlx::Executor<'a, Database = sqlx::Sqlite>,
{
    let entries = sqlx::query_as::<_, SkillPlanEntry>(
        "SELECT entry_id, plan_id, skill_type_id, planned_level, sort_order, entry_type, notes
         FROM skill_plan_entries
         WHERE plan_id = ?
         ORDER BY sort_order",
    )
    .bind(plan_id)
    .fetch_all(executor)
    .await?;

    Ok(entries)
}

/// A single entry to write when replacing a plan's entries wholesale.
/// `sort_order` is derived from the position in the supplied slice, so it is
/// not carried here.
pub struct ReplacePlanEntry {
    pub skill_type_id: i64,
    pub planned_level: i64,
    pub entry_type: String,
    pub notes: Option<String>,
}

/// Replace a plan's entries with an exact supplied snapshot: clear every
/// existing row for the plan, then insert `entries` in order with a dense,
/// sequential `sort_order` starting at 0. Runs in one transaction. An empty
/// slice clears the plan. Existing rows are deleted and re-created, so their
/// `entry_id`s are not preserved.
pub async fn replace_plan_entries(
    pool: &Pool,
    plan_id: i64,
    entries: &[ReplacePlanEntry],
) -> Result<()> {
    let mut tx = pool.begin().await?;

    sqlx::query("DELETE FROM skill_plan_entries WHERE plan_id = ?")
        .bind(plan_id)
        .execute(&mut *tx)
        .await?;

    for (index, entry) in entries.iter().enumerate() {
        sqlx::query(
            "INSERT INTO skill_plan_entries (plan_id, skill_type_id, planned_level, sort_order, entry_type, notes)
             VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(plan_id)
        .bind(entry.skill_type_id)
        .bind(entry.planned_level)
        .bind(index as i64)
        .bind(&entry.entry_type)
        .bind(&entry.notes)
        .execute(&mut *tx)
        .await?;
    }

    sqlx::query("UPDATE skill_plans SET updated_at = ? WHERE plan_id = ?")
        .bind(chrono::Utc::now().timestamp())
        .bind(plan_id)
        .execute(&mut *tx)
        .await?;

    tx.commit().await?;

    Ok(())
}

pub async fn get_plan_nodes_in_order(pool: &Pool, plan_id: i64) -> Result<Vec<(i64, i64)>> {
    let nodes = sqlx::query_as::<_, (i64, i64)>(
        "SELECT skill_type_id, planned_level
         FROM skill_plan_entries
         WHERE plan_id = ?
         ORDER BY sort_order",
    )
    .bind(plan_id)
    .fetch_all(pool)
    .await?;

    Ok(nodes)
}

/// Assign `plan_id` to `parent_plan_id` (or detach it with `None`). Nesting is
/// one level deep: a parent cannot itself have a parent, and a plan that already
/// has children cannot become a child.
pub async fn set_plan_parent(pool: &Pool, plan_id: i64, parent_plan_id: Option<i64>) -> Result<()> {
    let mut tx = pool.begin().await?;

    if get_skill_plan(&mut *tx, plan_id).await?.is_none() {
        bail!("Plan {} not found", plan_id);
    }

    let parent_sort_order = match parent_plan_id {
        None => 0,
        Some(parent_id) => {
            if parent_id == plan_id {
                bail!("A plan cannot be its own parent");
            }
            let parent = get_skill_plan(&mut *tx, parent_id)
                .await?
                .ok_or_else(|| anyhow::anyhow!("Parent plan {} not found", parent_id))?;
            if parent.parent_plan_id.is_some() {
                bail!(
                    "\"{}\" is already a child plan and cannot have children",
                    parent.name
                );
            }
            let child_count: i64 =
                sqlx::query_scalar("SELECT COUNT(*) FROM skill_plans WHERE parent_plan_id = ?")
                    .bind(plan_id)
                    .fetch_one(&mut *tx)
                    .await?;
            if child_count > 0 {
                bail!("A plan with child plans cannot be assigned to a parent");
            }
            sqlx::query_scalar(
                "SELECT COALESCE(MAX(parent_sort_order), -1) + 1 FROM skill_plans
                 WHERE parent_plan_id = ? AND plan_id != ?",
            )
            .bind(parent_id)
            .bind(plan_id)
            .fetch_one(&mut *tx)
            .await?
        }
    };

    sqlx::query(
        "UPDATE skill_plans SET parent_plan_id = ?, parent_sort_order = ? WHERE plan_id = ?",
    )
    .bind(parent_plan_id)
    .bind(parent_sort_order)
    .bind(plan_id)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;

    Ok(())
}

pub async fn get_child_plan_ids(pool: &Pool, parent_plan_id: i64) -> Result<Vec<i64>> {
    let ids = sqlx::query_scalar::<_, i64>(
        "SELECT plan_id FROM skill_plans
         WHERE parent_plan_id = ?
         ORDER BY parent_sort_order, plan_id",
    )
    .bind(parent_plan_id)
    .fetch_all(pool)
    .await?;

    Ok(ids)
}

/// The plan's own entries followed by each child plan's entries, keeping only
/// the first occurrence of each `(skill, level)`. Same first-wins semantics as
/// `skill_plans::merge::merge_plan_entries`, so prerequisite order stays valid.
/// Each entry keeps the `plan_id` of the plan it came from.
pub async fn get_effective_plan_entries(pool: &Pool, plan_id: i64) -> Result<Vec<SkillPlanEntry>> {
    let mut source_ids = vec![plan_id];
    source_ids.extend(get_child_plan_ids(pool, plan_id).await?);

    let mut seen = HashSet::new();
    let mut effective = Vec::new();
    for source_id in source_ids {
        for entry in get_plan_entries(pool, source_id).await? {
            if seen.insert((entry.skill_type_id, entry.planned_level)) {
                effective.push(entry);
            }
        }
    }

    Ok(effective)
}

pub async fn get_effective_plan_nodes_in_order(
    pool: &Pool,
    plan_id: i64,
) -> Result<Vec<(i64, i64)>> {
    Ok(get_effective_plan_entries(pool, plan_id)
        .await?
        .into_iter()
        .map(|e| (e.skill_type_id, e.planned_level))
        .collect())
}

pub async fn update_plan_entry(
    pool: &Pool,
    entry_id: i64,
    planned_level: Option<i64>,
    entry_type: Option<&str>,
    notes: Option<&str>,
) -> Result<()> {
    let mut updates = Vec::new();

    if planned_level.is_some() {
        updates.push("planned_level = ?");
    }

    if entry_type.is_some() {
        updates.push("entry_type = ?");
    }

    if notes.is_some() {
        updates.push("notes = ?");
    }

    if updates.is_empty() {
        return Ok(());
    }

    let query = format!(
        "UPDATE skill_plan_entries SET {} WHERE entry_id = ?",
        updates.join(", ")
    );

    let mut query_builder = sqlx::query(sqlx::AssertSqlSafe(query.as_str()));

    if let Some(level) = planned_level {
        query_builder = query_builder.bind(level);
    }

    if let Some(etype) = entry_type {
        query_builder = query_builder.bind(etype);
    }

    if let Some(notes_val) = notes {
        query_builder = query_builder.bind(notes_val);
    }

    query_builder = query_builder.bind(entry_id);

    query_builder.execute(pool).await?;

    Ok(())
}

pub async fn delete_plan_entry(pool: &Pool, entry_id: i64) -> Result<()> {
    sqlx::query("DELETE FROM skill_plan_entries WHERE entry_id = ?")
        .bind(entry_id)
        .execute(pool)
        .await?;

    Ok(())
}

pub async fn reorder_plan_entries(pool: &Pool, plan_id: i64, entry_ids: &[i64]) -> Result<()> {
    let mut tx = pool.begin().await?;

    for (index, entry_id) in entry_ids.iter().enumerate() {
        sqlx::query(
            "UPDATE skill_plan_entries SET sort_order = ? WHERE entry_id = ? AND plan_id = ?",
        )
        .bind(index as i64)
        .bind(entry_id)
        .bind(plan_id)
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;

    Ok(())
}

pub async fn get_skill_type_id_by_name(pool: &Pool, skill_name: &str) -> Result<Option<i64>> {
    let type_id = sqlx::query_scalar::<_, i64>(
        "SELECT type_id FROM sde_types WHERE name = ? AND published = 1",
    )
    .bind(skill_name)
    .fetch_optional(pool)
    .await?;

    Ok(type_id)
}

pub async fn search_skills(pool: &Pool, query: &str) -> Result<Vec<(i64, String)>> {
    let search_pattern = format!("%{}%", query);
    let skills = sqlx::query_as::<_, (i64, String)>(
        "SELECT type_id, name FROM sde_types
         WHERE group_id IN (SELECT group_id FROM sde_groups WHERE category_id = 16)
         AND published = 1
         AND name LIKE ?
         ORDER BY name
         LIMIT 100",
    )
    .bind(&search_pattern)
    .fetch_all(pool)
    .await?;

    Ok(skills)
}

pub async fn get_entry_type<'a, E>(
    executor: E,
    plan_id: i64,
    skill_id: i64,
    level: i64,
) -> Result<Option<String>>
where
    E: sqlx::Executor<'a, Database = sqlx::Sqlite>,
{
    let entry_type = sqlx::query_scalar::<_, String>(
        "SELECT entry_type FROM skill_plan_entries WHERE plan_id = ? AND skill_type_id = ? AND planned_level = ?",
    )
    .bind(plan_id)
    .bind(skill_id)
    .bind(level)
    .fetch_optional(executor)
    .await?;

    Ok(entry_type)
}

pub async fn delete_skill_from_plan(pool: &Pool, plan_id: i64, skill_type_id: i64) -> Result<()> {
    sqlx::query("DELETE FROM skill_plan_entries WHERE plan_id = ? AND skill_type_id = ?")
        .bind(plan_id)
        .bind(skill_type_id)
        .execute(pool)
        .await?;

    Ok(())
}

pub async fn clear_plan_entries(pool: &Pool, plan_id: i64) -> Result<()> {
    sqlx::query("DELETE FROM skill_plan_entries WHERE plan_id = ?")
        .bind(plan_id)
        .execute(pool)
        .await?;

    Ok(())
}

pub async fn get_entry_details_by_id(
    pool: &Pool,
    entry_id: i64,
) -> Result<Option<(i64, i64, i64, String)>> {
    let details = sqlx::query_as::<_, (i64, i64, i64, String)>(
        "SELECT plan_id, skill_type_id, planned_level, entry_type
         FROM skill_plan_entries
         WHERE entry_id = ?",
    )
    .bind(entry_id)
    .fetch_optional(pool)
    .await?;

    Ok(details)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testdata::{fixtures, TestDb};

    const SPACESHIP_COMMAND: i64 = 3327;
    const CALDARI_FRIGATE: i64 = 3330;
    const GUNNERY: i64 = 3300;

    #[tokio::test]
    async fn set_plan_parent_enforces_single_level() {
        let db = TestDb::new().await.unwrap();
        let pool = &db.pool;
        let parent = fixtures::create_skill_plan(pool, "Parent").await;
        let child = fixtures::create_skill_plan(pool, "Child").await;
        let other = fixtures::create_skill_plan(pool, "Other").await;

        assert!(set_plan_parent(pool, parent, Some(parent)).await.is_err());

        set_plan_parent(pool, child, Some(parent)).await.unwrap();
        // A child cannot become a parent...
        assert!(set_plan_parent(pool, other, Some(child)).await.is_err());
        // ...and a parent cannot become a child.
        assert!(set_plan_parent(pool, parent, Some(other)).await.is_err());

        set_plan_parent(pool, other, Some(parent)).await.unwrap();
        assert_eq!(
            get_child_plan_ids(pool, parent).await.unwrap(),
            vec![child, other]
        );

        set_plan_parent(pool, child, None).await.unwrap();
        assert_eq!(get_child_plan_ids(pool, parent).await.unwrap(), vec![other]);
    }

    #[tokio::test]
    async fn deleting_parent_detaches_children() {
        let db = TestDb::new().await.unwrap();
        let pool = &db.pool;
        let parent = fixtures::create_skill_plan(pool, "Parent").await;
        let child = fixtures::create_skill_plan(pool, "Child").await;
        set_plan_parent(pool, child, Some(parent)).await.unwrap();

        delete_skill_plan(pool, parent).await.unwrap();

        let child_plan = get_skill_plan(pool, child).await.unwrap().unwrap();
        assert_eq!(child_plan.parent_plan_id, None);
    }

    #[tokio::test]
    async fn effective_entries_are_own_then_children_deduplicated() {
        let db = TestDb::new_with_sde().await.unwrap();
        let pool = &db.pool;
        let parent = fixtures::create_skill_plan(pool, "Parent").await;
        let first = fixtures::create_skill_plan(pool, "First").await;
        let second = fixtures::create_skill_plan(pool, "Second").await;

        fixtures::add_plan_entry(pool, parent, GUNNERY, 1, "Planned").await;
        fixtures::add_plan_entry(pool, first, SPACESHIP_COMMAND, 1, "Planned").await;
        fixtures::add_plan_entry(pool, first, CALDARI_FRIGATE, 1, "Planned").await;
        fixtures::add_plan_entry(pool, second, GUNNERY, 1, "Planned").await;
        fixtures::add_plan_entry(pool, second, GUNNERY, 2, "Planned").await;

        set_plan_parent(pool, first, Some(parent)).await.unwrap();
        set_plan_parent(pool, second, Some(parent)).await.unwrap();

        let entries = get_effective_plan_entries(pool, parent).await.unwrap();
        let nodes: Vec<(i64, i64, i64)> = entries
            .iter()
            .map(|e| (e.plan_id, e.skill_type_id, e.planned_level))
            .collect();
        assert_eq!(
            nodes,
            vec![
                (parent, GUNNERY, 1),
                (first, SPACESHIP_COMMAND, 1),
                (first, CALDARI_FRIGATE, 1),
                (second, GUNNERY, 2),
            ]
        );

        // A child's own effective plan is just itself.
        assert_eq!(
            get_effective_plan_nodes_in_order(pool, second)
                .await
                .unwrap(),
            vec![(GUNNERY, 1), (GUNNERY, 2)]
        );
    }
}

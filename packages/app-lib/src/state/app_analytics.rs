//! BatxRinth: app analytics are removed.
//!
//! Upstream starts an analytics client here that sends events to Modrinth.
//! BatxRinth never starts it and never keeps an installation ID, so every
//! `analytics::add_event` call site is a no-op. The signatures match upstream
//! so its call sites merge without changes.

use modrinth_app_analytics_sdk::AppAnalytics;
use sqlx::SqlitePool;
use uuid::Uuid;

/// Never starts the analytics client, and deletes any installation ID an
/// earlier build stored.
pub(crate) async fn init(
    pool: &SqlitePool,
    _telemetry: bool,
) -> Option<AppAnalytics> {
    if let Err(error) = delete_installation_id(pool).await {
        tracing::warn!(
            "Failed to clear the analytics installation ID: {error}"
        );
    }
    None
}

/// Unreachable in practice: the API refuses a reset while telemetry is off,
/// and BatxRinth keeps telemetry off. Deletes the ID instead of creating one.
pub(crate) async fn reset_installation_id(
    pool: &SqlitePool,
) -> crate::Result<Uuid> {
    delete_installation_id(pool).await?;
    Ok(Uuid::nil())
}

/// Deletes the installation ID whatever `telemetry` says; there is never one.
pub(crate) async fn sync_installation_id(
    pool: &SqlitePool,
    _telemetry: bool,
) -> crate::Result<Option<Uuid>> {
    delete_installation_id(pool).await?;
    Ok(None)
}

async fn delete_installation_id(pool: &SqlitePool) -> crate::Result<()> {
    sqlx::query!(
        "
        DELETE FROM app_analytics
        WHERE id = 0
        ",
    )
    .execute(pool)
    .await?;

    Ok(())
}

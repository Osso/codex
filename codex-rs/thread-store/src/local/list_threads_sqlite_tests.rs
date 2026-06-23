use chrono::Utc;
use codex_protocol::ThreadId;
use codex_protocol::protocol::SessionSource;
use pretty_assertions::assert_eq;
use std::fs;
use tempfile::TempDir;
use uuid::Uuid;

use super::*;
use crate::ThreadStore;
use crate::local::LocalThreadStore;
use crate::local::LocalThreadStoreConfig;
use crate::local::test_support::test_config;
use crate::local::test_support::write_session_file;

async fn state_db_for_test(
    home: &TempDir,
    config: &LocalThreadStoreConfig,
) -> codex_rollout::StateDbHandle {
    let runtime = codex_state::StateRuntime::init(
        home.path().to_path_buf(),
        config.default_model_provider_id.clone(),
    )
    .await
    .expect("state db should initialize");
    runtime
        .mark_backfill_complete(/*last_watermark*/ None)
        .await
        .expect("backfill should be complete");
    runtime
}

async fn upsert_state_db_thread(
    runtime: &codex_rollout::StateDbHandle,
    config: &LocalThreadStoreConfig,
    home: &TempDir,
    uuid: Uuid,
    created_at: chrono::DateTime<Utc>,
    preview: &str,
    archived: bool,
) -> ThreadId {
    let thread_id = ThreadId::from_string(&uuid.to_string()).expect("valid thread id");
    let rollout_path = home.path().join(format!("rollout-{uuid}.jsonl"));
    fs::write(&rollout_path, "").expect("placeholder rollout file");
    let mut builder = codex_state::ThreadMetadataBuilder::new(
        thread_id,
        rollout_path,
        created_at,
        SessionSource::Cli,
    );
    builder.model_provider = Some(config.default_model_provider_id.clone());
    builder.cwd = home.path().to_path_buf();
    builder.cli_version = Some("test_version".to_string());
    let mut metadata = builder.build(config.default_model_provider_id.as_str());
    metadata.first_user_message = Some(preview.to_string());
    metadata.preview = metadata.first_user_message.clone();
    if archived {
        metadata.archived_at = Some(metadata.updated_at);
    }
    runtime
        .upsert_thread(&metadata)
        .await
        .expect("state db upsert should succeed");
    thread_id
}

fn list_params(page_size: usize) -> ListThreadsParams {
    ListThreadsParams {
        page_size,
        cursor: None,
        sort_key: ThreadSortKey::UpdatedAt,
        sort_direction: SortDirection::Desc,
        allowed_sources: Vec::new(),
        model_providers: None,
        cwd_filters: None,
        archived: false,
        search_term: None,
        parent_thread_id: None,
        use_state_db_only: false,
    }
}

#[tokio::test]
async fn list_threads_returns_sqlite_cursor_page_without_rollout_scan() {
    let home = TempDir::new().expect("temp dir");
    let config = test_config(home.path());
    let runtime = state_db_for_test(&home, &config).await;
    let store = LocalThreadStore::new(config.clone(), Some(runtime.clone()));
    let newer_id = upsert_state_db_thread(
        &runtime,
        &config,
        &home,
        Uuid::from_u128(107),
        Utc::now(),
        "newer db preview",
        /*archived*/ false,
    )
    .await;
    let older_id = upsert_state_db_thread(
        &runtime,
        &config,
        &home,
        Uuid::from_u128(108),
        Utc::now() - chrono::Duration::seconds(60),
        "older db preview",
        /*archived*/ false,
    )
    .await;

    let first_page = store
        .list_threads(list_params(/*page_size*/ 1))
        .await
        .expect("first page");
    let mut second_params = list_params(/*page_size*/ 1);
    second_params.cursor = first_page.next_cursor.clone();
    let second_page = store
        .list_threads(second_params)
        .await
        .expect("second page");

    assert_eq!(first_page.items.len(), 1);
    assert_eq!(first_page.items[0].thread_id, newer_id);
    assert_eq!(second_page.items.len(), 1);
    assert_eq!(second_page.items[0].thread_id, older_id);
    assert_eq!(
        second_page.items[0].first_user_message.as_deref(),
        Some("older db preview")
    );
}

#[tokio::test]
async fn list_threads_falls_back_to_rollout_scan_when_sqlite_empty_first_page() {
    let home = TempDir::new().expect("temp dir");
    let config = test_config(home.path());
    let runtime = state_db_for_test(&home, &config).await;
    let store = LocalThreadStore::new(config, Some(runtime));
    let uuid = Uuid::from_u128(109);
    write_session_file(home.path(), "2025-01-03T14-00-00", uuid).expect("session file");

    let page = store
        .list_threads(list_params(/*page_size*/ 10))
        .await
        .expect("thread listing");

    let thread_id = ThreadId::from_string(&uuid.to_string()).expect("valid thread id");
    assert_eq!(page.items.len(), 1);
    assert_eq!(page.items[0].thread_id, thread_id);
    assert_eq!(page.items[0].preview, "Hello from user");
}

#[tokio::test]
async fn list_threads_state_db_only_returns_empty_sqlite_page_without_rollout_scan() {
    let home = TempDir::new().expect("temp dir");
    let config = test_config(home.path());
    let runtime = state_db_for_test(&home, &config).await;
    let store = LocalThreadStore::new(config, Some(runtime));
    write_session_file(home.path(), "2025-01-03T15-00-00", Uuid::from_u128(112))
        .expect("session file");
    let mut params = list_params(/*page_size*/ 10);
    params.use_state_db_only = true;

    let page = store
        .list_threads(params)
        .await
        .expect("state db only listing");

    assert!(page.items.is_empty());
    assert_eq!(page.next_cursor, None);
}

#[tokio::test]
async fn list_threads_selects_active_or_archived_collection_from_sqlite() {
    let home = TempDir::new().expect("temp dir");
    let config = test_config(home.path());
    let runtime = state_db_for_test(&home, &config).await;
    let store = LocalThreadStore::new(config.clone(), Some(runtime.clone()));
    let active_id = upsert_state_db_thread(
        &runtime,
        &config,
        &home,
        Uuid::from_u128(110),
        Utc::now(),
        "active db preview",
        /*archived*/ false,
    )
    .await;
    let archived_id = upsert_state_db_thread(
        &runtime,
        &config,
        &home,
        Uuid::from_u128(111),
        Utc::now() - chrono::Duration::seconds(60),
        "archived db preview",
        /*archived*/ true,
    )
    .await;

    let active = store
        .list_threads(list_params(/*page_size*/ 10))
        .await
        .expect("active listing");
    let mut archived_params = list_params(/*page_size*/ 10);
    archived_params.archived = true;
    let archived = store
        .list_threads(archived_params)
        .await
        .expect("archived listing");

    assert_eq!(active.items.len(), 1);
    assert_eq!(active.items[0].thread_id, active_id);
    assert_eq!(active.items[0].archived_at, None);
    assert_eq!(archived.items.len(), 1);
    assert_eq!(archived.items[0].thread_id, archived_id);
    assert_eq!(
        archived.items[0].archived_at,
        Some(archived.items[0].updated_at)
    );
}

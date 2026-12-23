#![recursion_limit = "256"]

use std::sync::Arc;
use std::time::Duration;

use oneclient_auth::offline_account;
use oneclient_common::domain::GameLoader;
use oneclient_core::clusters::CreateClusterOptions;
use oneclient_events::LaunchStage;

#[tokio::test]
async fn a_launch_waiting_for_another_one_can_be_stopped() {
    let state = oneclient_core::dev::ephemeral_state().await.unwrap();
    let global = state.settings.read().global_game_settings.clone();
    let cluster = state
        .clusters
        .create(
            &global,
            CreateClusterOptions::new("Waiting", "1.21.1", GameLoader::Vanilla),
        )
        .await
        .unwrap();

    let _other_launch = state.games.launch_slot().await;
    let launching = Arc::clone(&state);
    let launch = tokio::spawn(async move {
        let account = offline_account("Player".to_string());
        oneclient_core::launch_cluster(&launching, cluster.id, &account, false).await
    });
    while state.games.stage(cluster.id) != Some(LaunchStage::Waiting) {
        tokio::time::sleep(Duration::from_millis(5)).await;
    }

    assert!(state.games.kill(cluster.id), "nothing to stop");
    let err = tokio::time::timeout(Duration::from_secs(5), launch)
        .await
        .expect("the launch kept waiting")
        .unwrap()
        .unwrap_err();
    assert!(err.is_cancelled(), "{err}");
    assert!(!state.games.is_active(cluster.id));
}

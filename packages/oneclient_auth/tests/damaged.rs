use oneclient_auth::{AccountKind, CredentialsStore, MinecraftAccount, offline_account};

fn microsoft_account(username: &str) -> MinecraftAccount {
    let mut account = offline_account(username.to_string());
    account.kind = AccountKind::Microsoft;
    account.refresh_token = format!("refresh-{username}");
    account
}

#[tokio::test]
async fn a_damaged_auth_file_is_kept_when_someone_signs_in_again() {
    let dir = std::env::temp_dir().join(format!("grisou-auth-damaged-{}", uuid::Uuid::new_v4()));
    oneclient_common::paths::set_launcher_dir(dir.clone());

    let mut store = CredentialsStore::default();
    store
        .commit_account(microsoft_account("First"))
        .await
        .unwrap();
    let path = oneclient_common::paths::auth_file().unwrap();
    let mut damaged = std::fs::read(&path).unwrap();
    damaged.pop();
    std::fs::write(&path, &damaged).unwrap();

    let mut store = CredentialsStore::load().await.unwrap();
    store
        .commit_account(microsoft_account("Second"))
        .await
        .unwrap();
    store
        .commit_account(microsoft_account("Third"))
        .await
        .unwrap();

    let kept = std::fs::read(dir.join("auth.json.corrupt"));
    let accounts = CredentialsStore::load().await.unwrap().list_accounts();
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!(kept.ok(), Some(damaged));
    assert_eq!(accounts.len(), 2);
}

use super::*;

pub(super) fn migrate_xtreme_release_repo(settings: &mut UserSettings) {
    if legacy_engine::retired_repository(&settings.xtreme_release_repo) {
        settings.xtreme_release_repo = default_xtreme_release_repo();
    }
}

pub(super) fn load_settings(path: &Path) -> Result<UserSettings, String> {
    let mut settings: UserSettings = read_json_state_file(path)
        .map_err(|error| format!("Cannot read settings: {error}"))?
        .unwrap_or_default();
    migrate_xtreme_release_repo(&mut settings);
    for share in &mut settings.link_shares {
        if let Ok(metadata) = fs::metadata(&share.path) {
            share.directory = metadata.is_dir();
        }
    }
    hydrate_and_migrate_secrets(&mut settings)?;
    write_settings(path, &settings)?;
    Ok(settings)
}

pub(super) fn migrate_secret(account: &str, in_memory: &mut String) -> Result<(), String> {
    if let Some(secret) = vault_load(account)? {
        in_memory.zeroize();
        *in_memory = secret;
        return Ok(());
    }
    vault_store_verified(account, in_memory)
}

pub(super) fn hydrate_and_migrate_secrets(settings: &mut UserSettings) -> Result<(), String> {
    migrate_secret(VAULT_BRIDGE_TOKEN, &mut settings.bridge_token)?;
    migrate_secret(VAULT_LINK_PASSWORD, &mut settings.link_password)?;
    if settings.link_password.len() < 24 {
        settings.link_password.zeroize();
        settings.link_password = default_link_password();
        vault_store_verified(VAULT_LINK_PASSWORD, &settings.link_password)?;
    }

    if let Some(mut legacy) = settings.proxy_password.take() {
        if vault_load(VAULT_PROXY_PASSWORD)?.is_none() {
            vault_store_verified(VAULT_PROXY_PASSWORD, &legacy)?;
        }
        legacy.zeroize();
    }
    settings.proxy_password = vault_load(VAULT_PROXY_PASSWORD)?;

    for credential in &mut settings.legacy_website_credentials {
        let account = website_vault_account(&credential.host);
        let secret = vault_load(&account)?.unwrap_or_else(|| credential.password.clone());
        if !secret.is_empty()
            && !settings
                .host_rules
                .iter()
                .any(|rule| rule.pattern == credential.host)
        {
            vault_store_verified(&host_rule_vault_account(&credential.host), &secret)?;
            settings.host_rules.push(HostRule {
                pattern: credential.host.clone(),
                username: Some(credential.username.clone()),
                password: secret,
                user_agent: None,
                connections: None,
                bandwidth_limit: None,
            });
        }
        let _ = vault_delete(&account);
        credential.password.zeroize();
    }
    settings.legacy_website_credentials.clear();
    for rule in &mut settings.host_rules {
        let account = host_rule_vault_account(&rule.pattern);
        if !rule.password.is_empty() && vault_load(&account)?.is_none() {
            vault_store_verified(&account, &rule.password)?;
        }
        rule.password.zeroize();
        rule.password = vault_load(&account)?.unwrap_or_default();
    }
    Ok(())
}

pub(super) fn write_settings(path: &Path, settings: &UserSettings) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let data = serde_json::to_vec_pretty(settings).map_err(|error| error.to_string())?;
    write_file_atomically(path, &data).map_err(|error| error.to_string())
}

pub(super) fn save_settings(state: &AppState, settings: &UserSettings) -> Result<(), String> {
    let result = write_settings(&state.settings_path, settings);
    record_persistence_result(state, "settings", &result);
    result
}

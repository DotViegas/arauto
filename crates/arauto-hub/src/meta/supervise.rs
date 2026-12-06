//! The supervision of the official engine (decision 0057; criteria C15), at the start and every
//! 5 minutes, in every organization that has an official number:
//!
//! - each number's state at Meta: connected once it is registered on the Cloud API; restricted
//!   while Meta restricts it or its account; keys refused, payment problem or not registered
//!   when Meta's answer says so, with an alert to the admin (requirements of the update,
//!   section 4). A round that reads the number well brings it back to connected (a restriction
//!   or a payment problem a send met only after [`number::OFFICIAL_HOLD_MS`]). Any other refusal
//!   of Meta changes no state: it is logged, and the next round asks again;
//! - its quality, the messaging limit of its business portfolio and the state of its display
//!   name, shown in the panel and in `whatsapp_status`, never enforced;
//! - the cache of templates of the Messaging account.
//!
//! Each official account of an organization is read with its own key: its numbers, its limit and
//! its templates are its own (decision 0061).
//!
//! The hub cannot correct Meta's settings (decision 0003, dated note): it reads them.

use std::sync::Arc;

use crate::channel::Hub;
use crate::core::number::NumberState;
use crate::db::{self, ResolvedOrg, SystemTask};
use arauto_protocol::errors::ErrorCode;

use crate::meta::cloud::{self, Failure, Trouble};
use crate::meta::ids::MetaId;
use crate::repo::number::{self, OfficialSeen};
use crate::repo::{RepoError, meta, meta_template};

/// Runs until the hub stops: once at once, then at every interval of the supervision.
pub(crate) async fn run(hub: Arc<Hub>) {
    let mut stopping = hub.stopping();
    loop {
        supervise(&hub).await;
        tokio::select! {
            biased;
            _ = stopping.wait_for(|stopping| *stopping) => return,
            () = tokio::time::sleep(hub.engines().interval()) => {}
        }
    }
}

/// One round, in every organization with an official number.
pub async fn supervise(hub: &Hub) {
    let organizations = match db::organizations_for_system_task(
        hub.pool(),
        SystemTask::OfficialEngine,
    )
    .await
    {
        Ok(organizations) => organizations,
        Err(error) => {
            tracing::error!(%error, "the organizations with an official number could not be read");
            return;
        }
    };
    for organization in organizations {
        if let Err(error) = organization_round(hub, organization).await {
            tracing::error!(%error, "the supervision of the official engine failed in an organization");
        }
    }
}

/// One round in an organization: every official account of it, each with its own key, its own
/// messaging limit and its own templates (decision 0061). An account that fails does not stop
/// the others.
async fn organization_round(hub: &Hub, organization: ResolvedOrg) -> Result<(), RepoError> {
    for engine in meta::list(hub.pool(), organization).await? {
        if let Err(error) = account_round(hub, organization, &engine).await {
            tracing::error!(
                %error,
                account = engine.account_name.as_str(),
                "the supervision of an official account failed"
            );
        }
    }
    Ok(())
}

async fn account_round(
    hub: &Hub,
    organization: ResolvedOrg,
    engine: &meta::MetaEngine,
) -> Result<(), RepoError> {
    let Some(key) = engine.access_key(hub.vault())? else {
        return Ok(());
    };
    let graph = hub.graph();
    let now = hub.now_ms();
    // Meta refusing the keys of the account itself, on a read that is about no number, is
    // told to the admin as the account's own alert, once while it is unseen.
    let mut keys_refused = false;
    let limit = match engine.account() {
        Some(account) => match cloud::messaging_limit(&*graph, &key, &account).await {
            Ok(limit) => limit,
            Err(failure) => {
                keys_refused |= failure.trouble == Some(Trouble::KeysRefused);
                None
            }
        },
        None => None,
    };
    for official in number::official_of(hub.pool(), organization, engine.engine_id).await? {
        let Some(phone) = official
            .phone_number_id
            .as_deref()
            .and_then(|id| MetaId::parse(id).ok())
        else {
            continue;
        };
        let mut connection = hub.pool().acquire().await?;
        match cloud::phone_state(&*graph, &key, &phone).await {
            Ok(seen) => {
                number::record_official_seen(
                    hub.pool(),
                    organization,
                    official.id,
                    &OfficialSeen {
                        quality: seen.quality,
                        limit,
                        name_status: seen.name_status.clone(),
                    },
                    now,
                )
                .await?;
                match (seen.status.as_deref(), seen.on_cloud_api) {
                    (Some("RESTRICTED" | "FLAGGED" | "BANNED"), _) => {
                        number::official_trouble(
                            &mut connection,
                            organization,
                            official.id,
                            Trouble::Restricted.state(),
                            Trouble::Restricted.alert(),
                            ErrorCode::Ar722,
                            now,
                        )
                        .await?;
                    }
                    // Registered on the Cloud API, read with the keys: in use. Before that it
                    // stays as it is.
                    (_, Some(true)) => {
                        if let Some(before) = number::set_official_state(
                            &mut connection,
                            organization,
                            official.id,
                            NumberState::Connected,
                            now,
                        )
                        .await?
                        {
                            tracing::info!(
                                number = %official.id,
                                from = before.as_str(),
                                "an official number is connected again"
                            );
                        }
                    }
                    _ => {}
                }
            }
            Err(Failure {
                code,
                trouble: Some(trouble),
                ..
            }) => {
                number::official_trouble(
                    &mut connection,
                    organization,
                    official.id,
                    trouble.state(),
                    trouble.alert(),
                    code,
                    now,
                )
                .await?;
            }
            Err(failure) => {
                tracing::warn!(
                    number = %official.id,
                    code = failure.code.as_str(),
                    "Meta did not answer the state of an official number"
                );
            }
        }
    }
    if let Some(account) = engine.account() {
        match cloud::templates(&*graph, &key, &account).await {
            Ok(templates) => {
                meta_template::replace(hub.pool(), organization, engine.engine_id, &templates, now)
                    .await?;
            }
            Err(failure) => keys_refused |= failure.trouble == Some(Trouble::KeysRefused),
        }
    }
    if keys_refused {
        meta::keys_refused_alert(hub.pool(), organization, &engine.account_name, now).await?;
    }
    Ok(())
}

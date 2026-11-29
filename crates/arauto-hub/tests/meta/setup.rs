//! The guided setup by the admin command, against the fake Meta: each live check and its fixed
//! sentence, the secrets that never come back, nothing of Meta's texts, the progress that
//! resumes, and the ticks.

use arauto_hub::admin::AdminError;
use arauto_hub::admin::meta::PastedIds;
use arauto_hub::admin::render::meta as render;
use arauto_hub::meta::checks::Finding;
use arauto_hub::meta::graph::Method;
use arauto_hub::meta::sentences::{Found, ResultKey};
use arauto_hub::meta::setup::{Step, StepState};
use arauto_testkit::meta::{ACCOUNT_ID, APP_ID, APP_SECRET, GOOD_KEY, KeyInfo, PLANTED, Phone};

use crate::{World, assert_absent};

fn of(findings: &[Finding], step: Step) -> &Finding {
    findings
        .iter()
        .find(|finding| finding.step == step)
        .unwrap_or_else(|| panic!("no finding for {}", step.as_str()))
}

async fn check(world: &World) -> Vec<Finding> {
    world
        .fixture
        .admin
        .meta_check(&world.vault, &world.meta, None, world.now())
        .await
        .unwrap()
}

#[tokio::test]
async fn before_anything_is_set_the_guide_says_where_to_start() {
    let world = World::new().await;
    let now = world.now();
    let admin = &world.fixture.admin;
    let guide = admin.meta_guide(&world.vault, None).await.unwrap();
    assert!(guide.engine.is_none());
    assert_eq!(guide.next, Some(Step::Portfolio));
    assert!(render::guide(&guide).text.contains("--app-id"));
    assert!(matches!(
        admin.meta_check(&world.vault, &world.meta, None, now).await,
        Err(AdminError::NoOfficialEngine)
    ));
    assert!(matches!(
        admin.meta_tick(Step::Payment, now).await,
        Err(AdminError::NoOfficialEngine)
    ));
    assert!(matches!(
        admin.meta_verify_value(&world.vault, None, now).await,
        Err(AdminError::NoOfficialEngine)
    ));
    assert!(world.meta.seen().is_empty(), "nothing was asked of Meta");
    let rows: i64 = sqlx::query_scalar("SELECT count(*) FROM engine WHERE kind = 'meta_cloud'")
        .fetch_one(&world.fixture.pool)
        .await
        .unwrap();
    assert_eq!(rows, 0);
}

#[tokio::test]
async fn a_text_pasted_in_the_wrong_field_is_refused_with_its_sentence_and_never_kept() {
    let world = World::new().await;
    let now = world.now();
    let admin = &world.fixture.admin;
    // The key in the field of the App ID.
    let Err(AdminError::MetaPaste(sentence)) = admin
        .meta_set_ids(
            &world.vault,
            &PastedIds {
                app: Some(GOOD_KEY),
                ..PastedIds::default()
            },
            now,
        )
        .await
    else {
        panic!("a key is not an id");
    };
    assert!(sentence.contains("looks like a key"), "{sentence}");
    assert!(sentence.contains("App ID"), "{sentence}");
    assert_absent(&sentence, &[GOOD_KEY]);
    // An id in the field of the key; a secret too short.
    let Err(AdminError::MetaPaste(sentence)) =
        admin.meta_set_key(&world.vault, ACCOUNT_ID, now).await
    else {
        panic!("an id is not a key");
    };
    assert!(sentence.contains("looks like an ID"), "{sentence}");
    assert!(matches!(
        admin.meta_set_app_secret(&world.vault, "abc", now).await,
        Err(AdminError::MetaPaste(_))
    ));
    assert_absent(&world.dump().await, &[GOOD_KEY]);
    let rows: i64 = sqlx::query_scalar("SELECT count(*) FROM engine_meta")
        .fetch_one(&world.fixture.pool)
        .await
        .unwrap();
    assert_eq!(rows, 0, "nothing was created by a refused paste");
}

#[tokio::test]
async fn a_good_setup_passes_every_check_and_the_guide_resumes_at_the_first_step_not_done() {
    let world = World::new().await;
    world.set_up().await;
    let findings = check(&world).await;
    let app = of(&findings, Step::App);
    assert_eq!(
        (app.state, app.result),
        (StepState::ObservedOk, ResultKey::AppFound)
    );
    assert_eq!(app.sentence(), "Found: the app Acme notices.");
    assert_eq!(
        of(&findings, Step::AppSecret).result,
        ResultKey::AppSecretAccepted
    );
    assert_eq!(
        of(&findings, Step::AccessKey).result,
        ResultKey::KeyAccepted
    );
    let account = of(&findings, Step::Account);
    assert_eq!(account.result, ResultKey::AccountFound);
    assert_eq!(account.sentence(), "Found: the Messaging account Acme.");
    let phone = of(&findings, Step::PhoneNumber);
    assert_eq!(phone.result, ResultKey::PhoneFound);
    // Only the last four digits of the telephone are ever shown.
    assert_eq!(
        phone.sentence(),
        "Found: the number ending in 4567, named Acme Test."
    );
    assert_eq!(
        (
            of(&findings, Step::Webhook).state,
            of(&findings, Step::Webhook).result
        ),
        (StepState::ObservedFailed, ResultKey::WebhookNotVerified)
    );
    assert_eq!(
        of(&findings, Step::AppSubscribed).result,
        ResultKey::AppNotSubscribed
    );
    assert_eq!(
        of(&findings, Step::SignedEvent).state,
        StepState::Pending,
        "a signed event is waited for, not failed"
    );
    assert_eq!(
        of(&findings, Step::DisplayName).result,
        ResultKey::DisplayNameApproved
    );
    assert_eq!(
        of(&findings, Step::BusinessVerification).result,
        ResultKey::BusinessVerified
    );
    // The one write of this part: the app subscribed, then checked.
    let subscribed = world
        .fixture
        .admin
        .meta_subscribe_app(&world.vault, &world.meta, world.now())
        .await
        .unwrap();
    assert_eq!(subscribed.result, ResultKey::AppSubscribed);
    assert!(world.meta.seen().iter().any(|seen| {
        seen.method == Method::Post
            && seen
                .target
                .ends_with(&format!("/{ACCOUNT_ID}/subscribed_apps"))
    }));
    // Another panel session or another admin: the same progress, from the database.
    let admin = &world.fixture.admin;
    let guide = admin.meta_guide(&world.vault, None).await.unwrap();
    assert_eq!(guide.next, Some(Step::TemplateKey));
    admin
        .meta_tick(Step::TemplateKey, world.now())
        .await
        .unwrap();
    let guide = admin.meta_guide(&world.vault, None).await.unwrap();
    assert_eq!(guide.next, Some(Step::Webhook));
    assert_eq!(guide.state(Step::Portfolio).0, StepState::ObservedOk);
    assert_eq!(guide.state(Step::TemplateKey).0, StepState::Ticked);
    assert_eq!(guide.state(Step::AccessKey).0, StepState::ObservedOk);
    let engine = guide.engine.as_ref().unwrap();
    assert!(engine.access_key_ok_at.is_some() && engine.app_secret_ok_at.is_some());
    let text = render::guide(&guide).text;
    assert!(text.contains("Next: The webhook address."), "{text}");
    assert!(text.contains("You said this is done"), "{text}");
    assert_absent(&text, &[GOOD_KEY, APP_SECRET]);
}

#[tokio::test]
async fn each_wrong_key_has_its_own_sentence() {
    let world = World::new().await;
    world.set_up().await;
    type Case = (&'static str, fn(&mut KeyInfo), ResultKey);
    let cases: [Case; 7] = [
        (
            "temporary",
            |key| key.expires_at = Some(1_900_000_000),
            ResultKey::KeyTemporary,
        ),
        (
            "person",
            |key| key.kind = Some("USER".to_owned()),
            ResultKey::KeyNotSystemUser,
        ),
        (
            "no messaging",
            |key| {
                key.scopes
                    .retain(|scope| scope != "whatsapp_business_messaging")
            },
            ResultKey::KeyCannotSend,
        ),
        (
            "no management",
            |key| {
                key.scopes
                    .retain(|scope| scope != "whatsapp_business_management")
            },
            ResultKey::KeyCannotManage,
        ),
        (
            "other app",
            |key| key.app_id = "1".to_owned(),
            ResultKey::KeyOfAnotherApp,
        ),
        ("revoked", |key| key.is_valid = false, ResultKey::KeyRefused),
        (
            "extra permission",
            |key| key.scopes.push("business_management".to_owned()),
            ResultKey::KeyAcceptedWithExtra,
        ),
    ];
    for (name, change, expected) in cases {
        world.meta.with(|state| {
            let mut key = KeyInfo::good();
            change(&mut key);
            state.keys.insert(GOOD_KEY.to_owned(), key);
        });
        let findings = world
            .fixture
            .admin
            .meta_check(
                &world.vault,
                &world.meta,
                Some(Step::AccessKey),
                world.now(),
            )
            .await
            .unwrap();
        let key = of(&findings, Step::AccessKey);
        assert_eq!(key.result, expected, "{name}");
        let ok = matches!(expected, ResultKey::KeyAcceptedWithExtra);
        assert_eq!(key.state == StepState::ObservedOk, ok, "{name}");
    }
    // The business_management permission is accepted and said not needed (criteria R7).
    assert!(
        ResultKey::KeyAcceptedWithExtra
            .template()
            .contains("does not need")
    );
}

#[tokio::test]
async fn a_wrong_app_secret_is_caught_before_any_signed_event() {
    let world = World::new().await;
    world.set_up().await;
    world
        .meta
        .with(|state| state.app_secret = "ffffffffffffffffffffffffffffffff".to_owned());
    let findings = check(&world).await;
    assert_eq!(
        (
            of(&findings, Step::AppSecret).state,
            of(&findings, Step::AppSecret).result
        ),
        (StepState::ObservedFailed, ResultKey::AppSecretRefused)
    );
    assert_eq!(of(&findings, Step::App).result, ResultKey::AppSecretRefused);
}

#[tokio::test]
async fn the_two_accounts_are_proved_by_their_reads() {
    let world = World::new().await;
    world.set_up().await;
    // The system user has the Messaging account and not the WhatsApp account.
    world.meta.with(|state| {
        let mut key = KeyInfo::good();
        key.phones = false;
        state.keys.insert(GOOD_KEY.to_owned(), key);
    });
    let findings = check(&world).await;
    assert_eq!(of(&findings, Step::Account).result, ResultKey::AccountFound);
    let phone = of(&findings, Step::PhoneNumber);
    assert_eq!(phone.result, ResultKey::NoAccessToWhatsappAccount);
    assert!(
        phone
            .sentence()
            .contains("both the WhatsApp account and the Messaging account")
    );
    // Neither account.
    world.meta.with(|state| {
        let mut key = KeyInfo::good();
        key.accounts.clear();
        state.keys.insert(GOOD_KEY.to_owned(), key);
    });
    let findings = check(&world).await;
    let account = of(&findings, Step::Account);
    assert_eq!(account.result, ResultKey::IdUnknown);
    assert!(
        account.sentence().contains("Messaging account ID"),
        "{}",
        account.sentence()
    );
    // A phone number id that is not in the account.
    world.meta.with(|state| {
        state.keys.insert(GOOD_KEY.to_owned(), KeyInfo::good());
        state.phones = vec![Phone {
            id: "111222333".to_owned(),
            display: "+1 555-010-0000".to_owned(),
            verified_name: "Other".to_owned(),
            name_status: None,
        }];
    });
    let findings = check(&world).await;
    assert_eq!(
        of(&findings, Step::PhoneNumber).result,
        ResultKey::PhoneNotInAccount
    );
    // The same id in two fields is found before any call.
    let before = world.meta.seen().len();
    world
        .fixture
        .admin
        .meta_set_ids(
            &world.vault,
            &PastedIds {
                phone_number: Some(ACCOUNT_ID),
                ..PastedIds::default()
            },
            world.now(),
        )
        .await
        .unwrap();
    let findings = check(&world).await;
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].result, ResultKey::IdSwapped);
    assert_eq!(world.meta.seen().len(), before);
}

#[tokio::test]
async fn meta_out_of_reach_never_undoes_what_was_observed() {
    let world = World::new().await;
    world.set_up().await;
    check(&world).await;
    world.meta.with(|state| state.unreachable = true);
    let findings = check(&world).await;
    assert_eq!(
        of(&findings, Step::Account).result,
        ResultKey::MetaUnreachable
    );
    assert_eq!(of(&findings, Step::Account).state, StepState::Pending);
    let guide = world
        .fixture
        .admin
        .meta_guide(&world.vault, None)
        .await
        .unwrap();
    assert_eq!(guide.state(Step::Account).0, StepState::ObservedOk);
    assert_eq!(guide.state(Step::AccessKey).0, StepState::ObservedOk);
    // Meta asks to wait: the same.
    world.meta.with(|state| {
        state.unreachable = false;
        state.refuse_all = Some((400, 4, None));
    });
    let findings = check(&world).await;
    assert_eq!(of(&findings, Step::Account).result, ResultKey::MetaBusy);
    let guide = world
        .fixture
        .admin
        .meta_guide(&world.vault, None)
        .await
        .unwrap();
    assert_eq!(guide.state(Step::Account).0, StepState::ObservedOk);
    // A code the table does not know: only its number.
    world
        .meta
        .with(|state| state.refuse_all = Some((400, 4242, None)));
    let findings = check(&world).await;
    let account = of(&findings, Step::Account);
    assert_eq!(account.result, ResultKey::MetaRefusedCode);
    assert_eq!(account.sentence(), "Meta refused it (code 4242).");
}

#[tokio::test]
async fn nothing_meta_wrote_and_no_secret_leaves_the_hub() {
    let world = World::new().await;
    world.set_up().await;
    // Every refusal carries Meta's texts, with the planted word in each.
    let mut printed = String::new();
    for (status, code, subcode) in [
        (400, 190, Some(463)),
        (403, 10, None),
        (400, 100, Some(33)),
        (400, 368, None),
        (500, 2, None),
        (400, 77, None),
    ] {
        world
            .meta
            .with(|state| state.refuse_all = Some((status, code, subcode)));
        let findings = check(&world).await;
        printed.push_str(&render::findings(&findings).text);
        for finding in &findings {
            printed.push_str(&finding.sentence());
            printed.push_str(&format!("{finding:?}"));
        }
    }
    world.meta.with(|state| state.refuse_all = None);
    printed.push_str(
        &render::guide(
            &world
                .fixture
                .admin
                .meta_guide(&world.vault, None)
                .await
                .unwrap(),
        )
        .text,
    );
    assert!(!printed.contains(PLANTED), "{printed}");
    assert_absent(&printed, &[GOOD_KEY, APP_SECRET]);
    let stored = world.dump().await;
    assert!(!stored.contains(PLANTED), "{stored}");
    assert_absent(&stored, &[GOOD_KEY, APP_SECRET]);
    // The key goes in the header; only `debug_token` carries it as the value Meta inspects, with
    // the app access key in the header.
    for seen in world.meta.seen() {
        if seen.target.contains("/debug_token?") {
            assert_eq!(seen.authorization, format!("Bearer {APP_ID}|{APP_SECRET}"));
        } else {
            assert!(!seen.target.contains(GOOD_KEY), "{}", seen.target);
            assert!(!seen.body.contains(GOOD_KEY));
            assert_eq!(seen.authorization, format!("Bearer {GOOD_KEY}"));
        }
    }
}

#[tokio::test]
async fn setting_a_key_or_a_secret_is_a_security_event_that_says_nothing_of_it() {
    let world = World::new().await;
    world.set_up().await;
    let rows: Vec<(String, serde_json::Value)> = sqlx::query_as(
        "SELECT action, details FROM audit WHERE action LIKE 'meta.%' OR \
         (action = 'engine.configured' AND details->>'kind' = 'meta_cloud') ORDER BY seq",
    )
    .fetch_all(&world.fixture.pool)
    .await
    .unwrap();
    let actions: Vec<&str> = rows.iter().map(|(action, _)| action.as_str()).collect();
    assert!(actions.contains(&"engine.configured"));
    assert!(actions.contains(&"meta.access_key_changed"));
    assert!(actions.contains(&"meta.app_secret_changed"));
    assert_absent(&format!("{rows:?}"), &[GOOD_KEY, APP_SECRET]);
}

#[tokio::test]
async fn a_changed_value_takes_back_what_was_observed_with_the_old_one() {
    let world = World::new().await;
    world.set_up().await;
    check(&world).await;
    let admin = &world.fixture.admin;
    admin
        .meta_set_app_secret(
            &world.vault,
            "0f1e2d3c4b5a69788796a5b4c3d2e1f0",
            world.now(),
        )
        .await
        .unwrap();
    let guide = admin.meta_guide(&world.vault, None).await.unwrap();
    for step in [Step::AppSecret, Step::App] {
        assert_eq!(guide.state(step).0, StepState::Pending, "{}", step.as_str());
    }
    assert_eq!(guide.state(Step::Account).0, StepState::ObservedOk);
    assert!(guide.engine.as_ref().unwrap().app_secret_ok_at.is_none());
    admin
        .meta_set_ids(
            &world.vault,
            &PastedIds {
                account: Some("123123123"),
                ..PastedIds::default()
            },
            world.now(),
        )
        .await
        .unwrap();
    let guide = admin.meta_guide(&world.vault, None).await.unwrap();
    for step in [Step::Account, Step::PhoneNumber, Step::DisplayName] {
        assert_eq!(guide.state(step).0, StepState::Pending, "{}", step.as_str());
    }
    assert_eq!(guide.state(Step::AccessKey).0, StepState::ObservedOk);
}

#[tokio::test]
async fn a_tick_never_stands_in_for_a_check_the_hub_makes() {
    let world = World::new().await;
    world.set_up().await;
    let admin = &world.fixture.admin;
    for step in [Step::App, Step::AccessKey, Step::Webhook, Step::SignedEvent] {
        assert!(
            matches!(
                admin.meta_tick(step, world.now()).await,
                Err(AdminError::StepObserved)
            ),
            "{}",
            step.as_str()
        );
    }
    assert!(matches!(
        admin
            .meta_check(&world.vault, &world.meta, Some(Step::Payment), world.now())
            .await,
        Err(AdminError::StepTickedOnly)
    ));
    // Meta shows the display name: once checked, no tick.
    check(&world).await;
    assert!(matches!(
        admin.meta_tick(Step::DisplayName, world.now()).await,
        Err(AdminError::StepObserved)
    ));
    // Another number, whose display name Meta does not show: the check says so, and then the
    // admin may tick it.
    let set = admin
        .meta_set_ids(
            &world.vault,
            &PastedIds {
                phone_number: Some("900800700601"),
                ..PastedIds::default()
            },
            world.now(),
        )
        .await
        .unwrap();
    assert!(!set.changed.is_empty());
    world.meta.with(|state| {
        state.phones[0].id = "900800700601".to_owned();
        state.phones[0].name_status = None;
    });
    let findings = admin
        .meta_check(
            &world.vault,
            &world.meta,
            Some(Step::DisplayName),
            world.now(),
        )
        .await
        .unwrap();
    assert_eq!(findings[0].result, ResultKey::NotShownByMeta);
    admin
        .meta_tick(Step::DisplayName, world.now())
        .await
        .unwrap();
    let guide = admin.meta_guide(&world.vault, None).await.unwrap();
    assert_eq!(guide.state(Step::DisplayName).0, StepState::Ticked);
    // A pending name is set and not declined: a notice, not a block.
    world
        .meta
        .with(|state| state.phones[0].name_status = Some("PENDING_REVIEW".to_owned()));
    let findings = admin
        .meta_check(
            &world.vault,
            &world.meta,
            Some(Step::DisplayName),
            world.now(),
        )
        .await
        .unwrap();
    assert_eq!(
        (findings[0].state, findings[0].result),
        (StepState::ObservedOk, ResultKey::DisplayNamePending)
    );
    world
        .meta
        .with(|state| state.phones[0].name_status = Some("DECLINED".to_owned()));
    let findings = admin
        .meta_check(
            &world.vault,
            &world.meta,
            Some(Step::DisplayName),
            world.now(),
        )
        .await
        .unwrap();
    assert_eq!(findings[0].result, ResultKey::DisplayNameDeclined);
}

#[tokio::test]
async fn the_portfolio_is_checked_against_the_owner_of_the_messaging_account() {
    let world = World::new().await;
    // Before the key: checked after it.
    world
        .fixture
        .admin
        .meta_set_ids(
            &world.vault,
            &PastedIds {
                portfolio: Some("300300300300"),
                account: Some(ACCOUNT_ID),
                ..PastedIds::default()
            },
            world.now(),
        )
        .await
        .unwrap();
    let findings = world
        .fixture
        .admin
        .meta_check(
            &world.vault,
            &world.meta,
            Some(Step::Portfolio),
            world.now(),
        )
        .await
        .unwrap();
    assert_eq!(findings[0].result, ResultKey::NeedsEarlierStep);
    assert!(findings[0].sentence().contains("The access key of Arauto"));
    world.set_up().await;
    let check_portfolio = || async {
        world
            .fixture
            .admin
            .meta_check(
                &world.vault,
                &world.meta,
                Some(Step::Portfolio),
                world.now(),
            )
            .await
            .unwrap()
            .remove(0)
    };
    assert_eq!(check_portfolio().await.result, ResultKey::PortfolioMatches);
    // Another owner.
    world
        .meta
        .with(|state| state.owner = Some("777777777".to_owned()));
    let mismatch = check_portfolio().await;
    assert_eq!(
        (mismatch.state, mismatch.result),
        (StepState::ObservedFailed, ResultKey::PortfolioMismatch)
    );
    assert!(
        world
            .fixture
            .admin
            .meta_tick(Step::Portfolio, world.now())
            .await
            .is_err()
    );
    // Meta does not show the field: the admin ticks it, once the hub saw nothing of it.
    world
        .fixture
        .admin
        .meta_set_ids(
            &world.vault,
            &PastedIds {
                portfolio: Some("300300300301"),
                ..PastedIds::default()
            },
            world.now(),
        )
        .await
        .unwrap();
    world.meta.with(|state| state.owner = None);
    let hidden = check_portfolio().await;
    assert_eq!(
        (hidden.state, hidden.result),
        (StepState::Pending, ResultKey::NotShownByMeta)
    );
    world
        .fixture
        .admin
        .meta_tick(Step::Portfolio, world.now())
        .await
        .unwrap();
    // The same code 100 while the same key cannot read the same account is a refusal of its id,
    // never a tick (criteria R8, point 8).
    world.meta.with(|state| state.account_unknown = true);
    let refused = check_portfolio().await;
    assert_eq!(refused.state, StepState::ObservedFailed, "{refused:?}");
    assert_ne!(refused.result, ResultKey::NotShownByMeta);
}

#[tokio::test]
async fn a_key_meta_says_no_expiry_of_is_not_taken_as_permanent() {
    let world = World::new().await;
    world.set_up().await;
    world.meta.with(|state| {
        state.keys.get_mut(GOOD_KEY).unwrap().expires_at = None;
    });
    let found = world
        .fixture
        .admin
        .meta_check(
            &world.vault,
            &world.meta,
            Some(Step::AccessKey),
            world.now(),
        )
        .await
        .unwrap();
    let key = found
        .iter()
        .find(|finding| finding.step == Step::AccessKey)
        .unwrap();
    assert_eq!(
        (key.state, key.result),
        (StepState::ObservedFailed, ResultKey::KeyExpiryUnknown)
    );
    assert!(
        key.result
            .sentence(&Found::none())
            .contains("create a permanent token (mission 4)")
    );
}

#[tokio::test]
async fn the_longest_key_the_hub_takes_is_judged_by_meta() {
    let world = World::new().await;
    world.set_up().await;
    let longest = format!(
        "EAA{}",
        "k".repeat(arauto_hub::meta::ids::ACCESS_KEY_MAX_LEN - 3)
    );
    world
        .meta
        .with(|state| state.keys.insert(longest.clone(), KeyInfo::good()));
    world
        .fixture
        .admin
        .meta_set_key(&world.vault, &longest, world.now())
        .await
        .unwrap();
    let found = world
        .fixture
        .admin
        .meta_check(
            &world.vault,
            &world.meta,
            Some(Step::AccessKey),
            world.now(),
        )
        .await
        .unwrap();
    let key = found
        .iter()
        .find(|finding| finding.step == Step::AccessKey)
        .unwrap();
    assert_eq!(
        (key.state, key.result),
        (StepState::ObservedOk, ResultKey::KeyAccepted)
    );
}

#[tokio::test]
async fn another_app_on_the_account_is_a_warning_and_is_left_alone() {
    let world = World::new().await;
    world.set_up().await;
    world
        .meta
        .with(|state| state.subscribed = vec!["999000999".to_owned()]);
    let check = || async {
        world
            .fixture
            .admin
            .meta_check(
                &world.vault,
                &world.meta,
                Some(Step::AppSubscribed),
                world.now(),
            )
            .await
            .unwrap()
            .remove(0)
    };
    assert_eq!(check().await.result, ResultKey::AppNotSubscribedOthers);
    world
        .fixture
        .admin
        .meta_subscribe_app(&world.vault, &world.meta, world.now())
        .await
        .unwrap();
    let after = check().await;
    assert_eq!(
        (after.state, after.result),
        (StepState::ObservedOk, ResultKey::AppSubscribedWithOthers)
    );
    // The other system's app is still there.
    assert!(
        world
            .meta
            .with(|state| state.subscribed.contains(&"999000999".to_owned()))
    );
}

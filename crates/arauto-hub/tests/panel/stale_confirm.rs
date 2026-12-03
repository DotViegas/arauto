//! A confirm window of the role is valid only for the state it was drawn from (decision 0058).
//!
//! Fake engine only. The state it covers: the number, its role, its Hermes, its list and the
//! steps. A different state writes nothing, audits nothing and shows the window from what is
//! saved.

use arauto_hub::core::access::{Grant, Scope, Verbs};
use arauto_hub::repo::number::NumberRole;
use arauto_hub::repo::order_number::{SetOutcome, Snapshot};

use crate::Browser;
use crate::numbers::{Rig, rig};
use crate::world::phone;

const T1: &str = "line-2 was changed after you opened this window. Nothing was saved. The window now shows what is saved: make your change again.";

fn plus(n: u32) -> String {
    format!("+{}", phone(n))
}

fn enc(text: &str) -> String {
    let mut out = String::new();
    for byte in text.bytes() {
        match byte {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'_' | b'.' => out.push(byte as char),
            other => out.push_str(&format!("%{other:02X}")),
        }
    }
    out
}

fn form(hermes: &str, telephones: &[String], extra: &str) -> String {
    format!(
        "alias=line-2&role=orders&hermes={}&telephones={}{extra}",
        enc(hermes),
        enc(&telephones.join("\n"))
    )
}

async fn ready() -> (Rig, String) {
    let rig = rig().await;
    rig.world.connected("line-2", &phone(1)).await;
    let name = rig.world.fixture.approved().await.0;
    rig.world
        .fixture
        .admin
        .access_grant(
            &name,
            "line-2",
            Grant {
                scope: Scope::All,
                verbs: Verbs {
                    read: true,
                    send: true,
                    modify: true,
                    wake: true,
                },
                can_start_chats: false,
            },
            rig.world.now(),
        )
        .await
        .unwrap();
    (rig, name)
}

/// The value of the hidden field `bound` of a confirm window.
fn bound_of(page: &str) -> String {
    let start = page
        .find("name=\"bound\" value=\"")
        .map(|at| at + "name=\"bound\" value=\"".len())
        .expect("the confirm carries its bound");
    let length = page[start..].find('"').unwrap();
    page[start..start + length].to_owned()
}

async fn audits(rig: &Rig) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM audit")
        .fetch_one(rig.world.hub().pool())
        .await
        .unwrap()
}

async fn state(rig: &Rig) -> (String, i64) {
    sqlx::query_as(
        "SELECT n.role, (SELECT count(*) FROM number_order_phone p WHERE p.number_id = n.id) \
         FROM number n WHERE n.alias = 'line-2'",
    )
    .fetch_one(rig.world.hub().pool())
    .await
    .unwrap()
}

async fn command(rig: &Rig, role: NumberRole, hermes: Option<&str>, list: &[String]) {
    rig.world
        .fixture
        .admin
        .number_role_set(
            &rig.world.vault,
            "line-2",
            role,
            hermes,
            list,
            rig.world.now(),
        )
        .await
        .unwrap();
}

/// Draws the confirm of "orders for `hermes`, listing 101 and 102" and returns its bound.
async fn drawn(rig: &Rig, hermes: &str) -> String {
    let asked = rig
        .post(
            "/whatsapps/role",
            &form(hermes, &[plus(101), plus(102)], ""),
        )
        .await;
    assert_eq!(asked.status, 200, "{}", asked.text());
    bound_of(&asked.text())
}

#[tokio::test]
async fn a_list_changed_after_the_confirm_was_drawn_writes_nothing() {
    for change in 0..3 {
        let (rig, hermes) = ready().await;
        command(&rig, NumberRole::Orders, Some(&hermes), &[plus(101)]).await;
        let bound = drawn(&rig, &hermes).await;
        // Added, removed, or swapped with the same count.
        let other: Vec<String> = match change {
            0 => vec![plus(101), plus(103)],
            1 => vec![],
            _ => vec![plus(104)],
        };
        command(&rig, NumberRole::Orders, Some(&hermes), &other).await;
        let before = (state(&rig).await, audits(&rig).await);
        let saved = rig
            .post(
                "/whatsapps/role",
                &form(
                    &hermes,
                    &[plus(101), plus(102)],
                    &format!("&confirmed=1&bound={bound}"),
                ),
            )
            .await;
        assert_eq!(saved.status, 409, "change {change}: {}", saved.text());
        let page = saved.text();
        assert!(page.contains(T1), "{page}");
        assert_eq!(
            (state(&rig).await, audits(&rig).await),
            before,
            "change {change}"
        );
        // The window shows what is saved, and nothing that was typed.
        assert!(!page.contains(&phone(102)), "typed values were dropped");
    }
}

#[tokio::test]
async fn a_role_or_steps_changed_after_the_confirm_was_drawn_writes_nothing() {
    let (rig, hermes) = ready().await;
    let bound = drawn(&rig, &hermes).await;
    // The role changed by the command: orders with another list.
    command(&rig, NumberRole::Orders, Some(&hermes), &[plus(105)]).await;
    let before = (state(&rig).await, audits(&rig).await);
    let saved = rig
        .post(
            "/whatsapps/role",
            &form(
                &hermes,
                &[plus(101), plus(102)],
                &format!("&confirmed=1&bound={bound}"),
            ),
        )
        .await;
    assert_eq!(saved.status, 409);
    assert!(saved.text().contains(T1));
    assert_eq!((state(&rig).await, audits(&rig).await), before);
    // The steps changed under a confirm drawn from the saved state.
    let bound = drawn(&rig, &hermes).await;
    sqlx::query("UPDATE number SET show_steps = TRUE WHERE alias = 'line-2'")
        .execute(rig.world.hub().pool())
        .await
        .unwrap();
    let before = (state(&rig).await, audits(&rig).await);
    let saved = rig
        .post(
            "/whatsapps/role",
            &form(
                &hermes,
                &[plus(101), plus(102)],
                &format!("&confirmed=1&bound={bound}"),
            ),
        )
        .await;
    assert_eq!(saved.status, 409);
    assert_eq!((state(&rig).await, audits(&rig).await), before);
}

#[tokio::test]
async fn a_confirm_of_the_state_that_was_shown_is_written_once() {
    let (rig, hermes) = ready().await;
    let bound = drawn(&rig, &hermes).await;
    let body = form(
        &hermes,
        &[plus(101), plus(102)],
        &format!("&confirmed=1&bound={bound}"),
    );
    let first = rig.post("/whatsapps/role", &body).await;
    assert_eq!(first.status, 303, "{}", first.text());
    assert_eq!(state(&rig).await, ("orders".to_owned(), 2));
    // The same confirm again: the state is no longer the one it was drawn from.
    let before = audits(&rig).await;
    let second = rig.post("/whatsapps/role", &body).await;
    assert_eq!(second.status, 409);
    assert_eq!(audits(&rig).await, before);
}

#[tokio::test]
async fn a_missing_or_forged_bound_is_as_stale_as_a_changed_state() {
    let (rig, hermes) = ready().await;
    let bound = drawn(&rig, &hermes).await;
    let other_session = {
        let mut rig = rig;
        let cookie = rig.other_session().await;
        (rig, cookie)
    };
    let (rig, cookie) = other_session;
    let list = [plus(101), plus(102)];
    let flipped: String = bound
        .chars()
        .map(|c| if c == '0' { '1' } else { '0' })
        .collect();
    let cases = [
        form(&hermes, &list, "&confirmed=1"),
        form(&hermes, &list, "&confirmed=1&bound="),
        form(&hermes, &list, "&confirmed=1&bound=not-hex"),
        form(&hermes, &list, &format!("&confirmed=1&bound={flipped}")),
        // The bound of this state for another choice of the list.
        form(
            &hermes,
            &[plus(101)],
            &format!("&confirmed=1&bound={bound}"),
        ),
    ];
    for body in cases {
        let saved = rig.post("/whatsapps/role", &body).await;
        assert_eq!(saved.status, 409, "{body}");
        assert!(saved.text().contains(T1));
        assert_eq!(state(&rig).await, ("public".to_owned(), 0));
    }
    // Another panel session cannot use it either.
    let body = form(&hermes, &list, &format!("&confirmed=1&bound={bound}"));
    let saved = rig
        .browser
        .post("/whatsapps/role", Some(&cookie), &body)
        .await;
    assert_eq!(saved.status, 409);
    assert_eq!(state(&rig).await, ("public".to_owned(), 0));
}

#[tokio::test]
async fn nothing_of_the_state_is_in_the_confirm_but_its_bound() {
    let (rig, hermes) = ready().await;
    command(&rig, NumberRole::Orders, Some(&hermes), &[plus(101)]).await;
    let asked = rig
        .post(
            "/whatsapps/role",
            &form(&hermes, &[plus(101), plus(102)], ""),
        )
        .await;
    let page = asked.text();
    let bound = bound_of(&page);
    assert_eq!(bound.len(), 64);
    assert!(
        bound
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    );
    // No address of the page carries the state.
    assert!(!page.contains("href=\"/whatsapps/role?bound"), "{page}");
}

#[tokio::test]
async fn the_comparison_is_made_inside_the_write_and_only_one_of_two_confirms_is_written() {
    let (rig, hermes) = ready().await;
    // Both confirms were drawn from the state "public, no list".
    let basis =
        |snapshot: &Snapshot| snapshot.role == NumberRole::Public && snapshot.phones.is_empty();
    let admin = &rig.world.fixture.admin;
    let now = rig.world.now();
    let list = [plus(101)];
    let second_list = [plus(102)];
    let one = admin.number_role_set_bound(
        &rig.world.vault,
        "line-2",
        NumberRole::Orders,
        Some(&hermes),
        &list,
        None,
        Some(&basis),
        now,
    );
    let two = admin.number_role_set_bound(
        &rig.world.vault,
        "line-2",
        NumberRole::Orders,
        Some(&hermes),
        &second_list,
        None,
        Some(&basis),
        now,
    );
    let (one, two) = tokio::join!(one, two);
    let written = [one.is_ok(), two.is_ok()].iter().filter(|ok| **ok).count();
    assert_eq!(
        written, 1,
        "exactly one of the two is written: {one:?} {two:?}"
    );
    let stale = [&one, &two]
        .iter()
        .filter(|outcome| matches!(outcome, Err(arauto_hub::admin::AdminError::RoleStale)))
        .count();
    assert_eq!(stale, 1);
    let _ = SetOutcome::Stale;
}

// ------------------------------------------------------------------------------ the Hermes

fn verbs() -> Grant {
    Grant {
        scope: Scope::All,
        verbs: Verbs {
            read: true,
            send: true,
            modify: true,
            wake: true,
        },
        can_start_chats: false,
    }
}

async fn another(rig: &Rig) -> String {
    rig.world.fixture.approved().await.0
}

async fn grant(rig: &Rig, hermes: &str) {
    rig.world
        .fixture
        .admin
        .access_grant(hermes, "line-2", verbs(), rig.world.now())
        .await
        .unwrap();
}

/// Removes the Hermes and has another one with the same name. The hub never reuses a name, so
/// the row of the removed one is renamed by force first.
async fn recreated(rig: &Rig, hermes: &str) {
    let admin = &rig.world.fixture.admin;
    admin.hermes_remove(hermes, rig.world.now()).await.unwrap();
    assert!(admin.hermes_add(hermes, rig.world.now()).await.is_err());
    sqlx::query("UPDATE hermes SET name = name || '-old' WHERE name = $1")
        .bind(hermes)
        .execute(rig.world.hub().pool())
        .await
        .unwrap();
    admin.hermes_add(hermes, rig.world.now()).await.unwrap();
}

fn to_public() -> String {
    "alias=line-2&role=public".to_owned()
}

async fn post(rig: &Rig, body: &str, bound: &str) -> (u16, String) {
    let answer = rig
        .post(
            "/whatsapps/role",
            &format!("{body}&confirmed=1&bound={bound}"),
        )
        .await;
    (answer.status, answer.text())
}

async fn drawn_public(rig: &Rig) -> String {
    let asked = rig.post("/whatsapps/role", &to_public()).await;
    assert_eq!(asked.status, 200, "{}", asked.text());
    bound_of(&asked.text())
}

#[tokio::test]
async fn the_confirm_to_public_is_bound_to_the_state_too() {
    let (rig, hermes) = ready().await;
    command(&rig, NumberRole::Orders, Some(&hermes), &[plus(101)]).await;
    let bound = drawn_public(&rig).await;
    command(&rig, NumberRole::Orders, Some(&hermes), &[plus(102)]).await;
    let before = (state(&rig).await, audits(&rig).await);
    let (status, page) = post(&rig, &to_public(), &bound).await;
    assert_eq!(status, 409, "{page}");
    assert!(page.contains(T1), "{page}");
    assert_eq!((state(&rig).await, audits(&rig).await), before);
}

#[tokio::test]
async fn a_hermes_changed_through_public_service_makes_the_old_confirm_stale() {
    let (rig, first) = ready().await;
    command(&rig, NumberRole::Orders, Some(&first), &[plus(101)]).await;
    let of_list = drawn(&rig, &first).await;
    let of_public = drawn_public(&rig).await;
    // The only way to another Hermes: public, the access taken from one and given to the other.
    let second = another(&rig).await;
    command(&rig, NumberRole::Public, None, &[]).await;
    rig.world
        .fixture
        .admin
        .access_remove(&first, "line-2", rig.world.now())
        .await
        .unwrap();
    grant(&rig, &second).await;
    command(&rig, NumberRole::Orders, Some(&second), &[plus(101)]).await;
    let before = (state(&rig).await, audits(&rig).await);
    for (body, bound) in [
        (form(&first, &[plus(101), plus(102)], ""), &of_list),
        (to_public(), &of_public),
    ] {
        let (status, page) = post(&rig, &body, bound).await;
        assert!(status >= 400, "{page}");
        assert_eq!((state(&rig).await, audits(&rig).await), before, "{page}");
    }
    let (status, page) = post(&rig, &to_public(), &of_public).await;
    assert_eq!(status, 409, "{page}");
    assert!(page.contains(T1), "{page}");
}

#[tokio::test]
async fn a_removed_hermes_makes_the_confirm_drawn_before_stale() {
    for back in [false, true] {
        let (rig, hermes) = ready().await;
        command(&rig, NumberRole::Orders, Some(&hermes), &[plus(101)]).await;
        let of_public = drawn_public(&rig).await;
        let of_list = drawn(&rig, &hermes).await;
        if back {
            recreated(&rig, &hermes).await;
        } else {
            rig.world
                .fixture
                .admin
                .hermes_remove(&hermes, rig.world.now())
                .await
                .unwrap();
        }
        let before = (state(&rig).await, audits(&rig).await);
        let (status, page) = post(&rig, &to_public(), &of_public).await;
        assert_eq!(status, 409, "back {back}: {page}");
        assert!(page.contains(T1), "{page}");
        let (status, page) =
            post(&rig, &form(&hermes, &[plus(101), plus(102)], ""), &of_list).await;
        assert!(status >= 400, "back {back}: {page}");
        assert_eq!(
            (state(&rig).await, audits(&rig).await),
            before,
            "back {back}"
        );
    }
}

#[tokio::test]
async fn a_chosen_hermes_removed_and_recreated_is_not_the_one_of_the_confirm() {
    let (rig, hermes) = ready().await;
    let bound = drawn(&rig, &hermes).await;
    recreated(&rig, &hermes).await;
    grant(&rig, &hermes).await;
    let before = (state(&rig).await, audits(&rig).await);
    let (status, page) = post(&rig, &form(&hermes, &[plus(101), plus(102)], ""), &bound).await;
    assert_eq!(status, 409, "{page}");
    assert!(page.contains(T1), "{page}");
    assert_eq!((state(&rig).await, audits(&rig).await), before);
}

#[tokio::test]
async fn a_direct_change_of_the_hermes_is_refused_before_any_confirm() {
    for role in [NumberRole::Orders, NumberRole::Both] {
        for gone in [false, true] {
            let (rig, first) = ready().await;
            command(&rig, role, Some(&first), &[plus(101)]).await;
            let second = another(&rig).await;
            if gone {
                rig.world
                    .fixture
                    .admin
                    .hermes_remove(&first, rig.world.now())
                    .await
                    .unwrap();
            }
            let before = (state(&rig).await, audits(&rig).await);
            let body = form(&second, &[plus(101)], "")
                .replace("role=orders", &format!("role={}", role.as_str()));
            let asked = rig.post("/whatsapps/role", &body).await;
            let page = asked.text();
            assert!(
                !page.contains("name=\"bound\""),
                "{role:?} gone {gone}: a confirm was drawn: {page}"
            );
            assert_eq!(
                (state(&rig).await, audits(&rig).await),
                before,
                "{role:?} gone {gone}"
            );
        }
    }
}

#[tokio::test]
async fn a_state_that_changed_and_came_back_equal_is_written() {
    let (rig, hermes) = ready().await;
    command(&rig, NumberRole::Orders, Some(&hermes), &[plus(101)]).await;
    let bound = drawn(&rig, &hermes).await;
    command(&rig, NumberRole::Orders, Some(&hermes), &[plus(103)]).await;
    command(&rig, NumberRole::Orders, Some(&hermes), &[plus(101)]).await;
    let (status, page) = post(&rig, &form(&hermes, &[plus(101), plus(102)], ""), &bound).await;
    assert_eq!(status, 303, "{page}");
    assert_eq!(state(&rig).await, ("orders".to_owned(), 2));
}

#[tokio::test]
async fn a_hub_restarted_between_the_window_and_the_click_writes_nothing() {
    let (mut rig, hermes) = ready().await;
    let bound = drawn(&rig, &hermes).await;
    rig.world.fixture.stop().await;
    rig.world.fixture.start().await;
    rig.browser = Browser::of(&rig.world.fixture);
    rig.cookie = rig.other_session().await;
    let (status, page) = post(&rig, &form(&hermes, &[plus(101), plus(102)], ""), &bound).await;
    assert_eq!(status, 409, "{page}");
    assert!(page.contains(T1), "{page}");
    assert_eq!(state(&rig).await, ("public".to_owned(), 0));
}

/// Neither the address of an answer, nor the audit, nor the bound carries a telephone.
#[tokio::test]
async fn no_telephone_goes_into_the_address_the_audit_or_the_bound() {
    let (rig, hermes) = ready().await;
    let bound = drawn(&rig, &hermes).await;
    let stale = rig
        .post(
            "/whatsapps/role",
            &form(
                &hermes,
                &[plus(101)],
                &format!("&confirmed=1&bound={bound}"),
            ),
        )
        .await;
    assert_eq!(stale.status, 409);
    let body = form(
        &hermes,
        &[plus(101), plus(102)],
        &format!("&confirmed=1&bound={bound}"),
    );
    let written = rig.post("/whatsapps/role", &body).await;
    assert_eq!(written.status, 303, "{}", written.text());
    let audit: Vec<String> = sqlx::query_scalar("SELECT action || ' ' || details::text FROM audit")
        .fetch_all(rig.world.hub().pool())
        .await
        .unwrap();
    assert!(!audit.is_empty());
    for telephone in [phone(101), phone(102)] {
        // The last digits are enough: no form of the telephone is there.
        let tail = &telephone[telephone.len() - 8..];
        assert!(!bound.contains(&telephone));
        assert!(!format!("{:?}", written.headers).contains(tail));
        assert!(!format!("{:?}", stale.headers).contains(tail));
        for line in &audit {
            assert!(!line.contains(tail), "{line}");
        }
    }
}

// ------------------------------------------------------------------------------ the prefill

/// The telephone of a number of the hub that the record of the Hermes names is offered like the
/// others, and listed when the admin confirms.
#[tokio::test]
async fn a_telephone_of_a_number_of_the_hub_is_offered_and_listed_like_the_others() {
    let (rig, hermes) = ready().await;
    rig.world.connected("line-x", &phone(2)).await;
    let edit = arauto_hub::admin::orders::OrdersEdit {
        takes_orders_on: Some(Some(plus(900))),
        self_chat: false,
        orders_from: Some(vec![plus(2), plus(111)]),
        outside_whatsapp: false,
    };
    rig.world
        .fixture
        .admin
        .hermes_orders_set(&rig.world.vault, &hermes, &edit, rig.world.now())
        .await
        .unwrap();
    let window = rig.get("/whatsapps/role?alias=line-2").await.text();
    let offered = window
        .split("data-prefill=\"")
        .nth(1)
        .and_then(|rest| rest.split('"').next())
        .unwrap_or_else(|| panic!("{window}"));
    assert!(offered.contains(&phone(2)), "{offered}");
    assert!(offered.contains(&phone(111)), "{offered}");
    let list = [plus(2), plus(111)];
    let asked = rig.post("/whatsapps/role", &form(&hermes, &list, "")).await;
    let bound = bound_of(&asked.text());
    let (status, page) = post(&rig, &form(&hermes, &list, ""), &bound).await;
    assert_eq!(status, 303, "{page}");
    assert_eq!(state(&rig).await, ("orders".to_owned(), 2));
}

// ------------------------------------------------------------------------------ "Show steps"

/// "Show steps" alone is saved with no confirm. A list that changes while that request is being
/// handled stays as changed: the request is stale and writes nothing.
#[tokio::test]
async fn a_list_that_changes_while_show_steps_is_saved_stays_as_changed() {
    let (rig, hermes) = ready().await;
    let list = [plus(101), plus(103)];
    command(&rig, NumberRole::Orders, Some(&hermes), &list).await;
    let pool = rig.world.hub().pool().clone();
    // The handler has read the number when it asks about the access of the Hermes: it waits
    // there, and one telephone leaves the list before it goes on.
    let mut holding = pool.begin().await.unwrap();
    sqlx::query("LOCK TABLE access IN ACCESS EXCLUSIVE MODE")
        .execute(&mut *holding)
        .await
        .unwrap();
    let body = form(&hermes, &list, "&steps=1");
    let change = async {
        let mut waiting = false;
        for _ in 0..500 {
            let held: i64 = sqlx::query_scalar(
                "SELECT count(*) FROM pg_locks l JOIN pg_database d ON d.oid = l.database \
                 WHERE NOT l.granted AND d.datname = current_database()",
            )
            .fetch_one(&pool)
            .await
            .unwrap();
            if held > 0 {
                waiting = true;
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
        assert!(waiting, "the request waits at the access");
        sqlx::query(
            "DELETE FROM number_order_phone WHERE id = \
             (SELECT p.id FROM number_order_phone p JOIN number n ON n.id = p.number_id \
              WHERE n.alias = 'line-2' LIMIT 1)",
        )
        .execute(&mut *holding)
        .await
        .unwrap();
        holding.commit().await.unwrap();
    };
    let (answer, ()) = tokio::join!(rig.post("/whatsapps/role", &body), change);
    assert_eq!(answer.status, 409, "{}", answer.text());
    assert!(answer.text().contains(T1), "{}", answer.text());
    assert_eq!(state(&rig).await, ("orders".to_owned(), 1));
    let steps: bool = sqlx::query_scalar("SELECT show_steps FROM number WHERE alias = 'line-2'")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert!(!steps);
}

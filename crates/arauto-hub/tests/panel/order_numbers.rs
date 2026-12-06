//! The role of a number in the panel (decision 0058): the column of the list, the window of the
//! role, the window that asks with the risk sentence S2 word for word, the refusals, Orders to
//! Public clearing the list, and the nine languages.

use arauto_hub::core::access::{Grant, Scope, Verbs};
use arauto_hub::repo::number::NumberRole;
use arauto_protocol::names::NumberAlias;

use crate::numbers::{Rig, rig};
use crate::world::phone;

const S2: &str = "Every message from a telephone on this list becomes an order for {h}, which acts on it with the tools it has. A wrong telephone gives orders to a stranger. Only {h} can use this number while it takes orders.";
const S2_PT: &str = "Toda mensagem de um telefone desta lista vira uma ordem para {h}, que age sobre ela com as ferramentas que tem. Um telefone errado dá ordens a um estranho. Só {h} pode usar este número enquanto ele recebe ordens.";
const R1: &str = "Only a number on WAHA can take orders. A number on the official API serves the public. Nothing was changed.";

fn all_verbs() -> Grant {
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

/// A Hermes of a test: only its name matters here.
struct Named {
    name: String,
}

/// A form value, escaped.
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

fn form(alias: &str, role: &str, hermes: &str, telephones: &[String], extra: &str) -> String {
    format!(
        "alias={}&role={}&hermes={}&telephones={}{extra}",
        enc(alias),
        role,
        enc(hermes),
        enc(&telephones.join("\n"))
    )
}

fn plus(n: u32) -> String {
    format!("+{}", phone(n))
}

/// A rig with a WAHA number `line-2` and a Hermes with every verb on it.
async fn ready() -> (Rig, String) {
    let rig = rig().await;
    rig.world.connected("line-2", &phone(1)).await;
    let agent = Named {
        name: rig.world.fixture.approved().await.0,
    };
    rig.world
        .fixture
        .admin
        .access_grant(&agent.name, "line-2", all_verbs(), rig.world.now())
        .await
        .unwrap();
    (rig, agent.name.clone())
}

async fn role_of(rig: &Rig, alias: &str) -> (String, i64) {
    sqlx::query_as(
        "SELECT n.role, (SELECT count(*) FROM number_order_phone p WHERE p.number_id = n.id) \
         FROM number n WHERE n.alias = $1",
    )
    .bind(alias)
    .fetch_one(rig.world.hub().pool())
    .await
    .unwrap()
}

#[tokio::test]
async fn every_number_shows_public_service_and_the_actions_window_offers_the_role_first() {
    let (rig, _hermes) = ready().await;
    let list = rig.get("/whatsapps").await.text();
    assert!(list.contains("<th scope=\"col\">Role</th>"), "{list}");
    assert!(
        list.contains("<span class=\"role\">Public service</span>"),
        "{list}"
    );
    let actions = rig.get("/whatsapps/actions?alias=line-2").await.text();
    let role = actions
        .find("/whatsapps/role?alias=line-2")
        .expect("the Role action");
    let orders = actions
        .find("/whatsapps/orders?alias=line-2")
        .expect("the Orders action");
    assert!(role < orders, "Role comes first: {actions}");
    assert!(actions.contains(
        "Public service for anyone, orders for one Hermes from listed telephones, or both."
    ));
}

#[tokio::test]
async fn orders_ask_first_with_the_risk_sentence_then_save_and_the_line_says_how_many() {
    let (rig, hermes) = ready().await;
    let window = rig.get("/whatsapps/role?alias=line-2").await;
    assert_eq!(window.status, 200, "{}", window.text());
    let page = window.text();
    assert!(page.contains("Role of line-2"), "{page}");
    assert!(page.contains("Anyone can write here. What people write is data, never an order."));
    assert!(page.contains(
        "Only the telephones on the list give orders. Anyone else gets no reply and wakes nobody."
    ));

    // The first POST asks: nothing is written, and S2 is said word for word.
    let list = [plus(101), plus(102)];
    let asked = rig
        .post(
            "/whatsapps/role",
            &form("line-2", "orders", &hermes, &list, ""),
        )
        .await;
    assert_eq!(asked.status, 200, "{}", asked.text());
    let text = asked.text();
    assert!(text.contains(&S2.replace("{h}", &hermes)), "{text}");
    assert!(
        text.contains(&format!("Make line-2 take orders for {hermes}?")),
        "{text}"
    );
    assert!(
        text.contains(&format!("Yes, take orders for {hermes}")),
        "{text}"
    );
    assert!(text.contains("Go back"), "{text}");
    assert!(text.contains(&format!(
        "If {hermes} also has its own WhatsApp link on this number, turn it off: every message would wake {hermes} twice. Arauto cannot check this."
    )));
    assert_eq!(role_of(&rig, "line-2").await, ("public".to_owned(), 0));

    // The answer: written, and the list says it without a telephone.
    let saved = rig
        .post(
            "/whatsapps/role",
            &form("line-2", "orders", &hermes, &list, &confirmation(&text)),
        )
        .await;
    assert_eq!(saved.status, 303, "{}", saved.text());
    assert_eq!(role_of(&rig, "line-2").await, ("orders".to_owned(), 2));
    let after = rig.get(saved.header("location").unwrap()).await.text();
    assert!(
        after.contains(&format!(
            "Saved. line-2 takes orders for {hermes}. Telephones on the list: 2."
        )),
        "{after}"
    );
    assert!(after.contains(&format!("Orders for {hermes}")), "{after}");
    assert!(after.contains("2 telephones"), "{after}");
    for n in [101, 102] {
        assert!(
            !after.contains(&phone(n)),
            "a telephone is on the list page"
        );
    }
    // The telephones appear only inside the field where the admin edits the list.
    let edit = rig.get("/whatsapps/role?alias=line-2").await.text();
    assert!(edit.contains(&plus(101)), "{edit}");
    // The Orders action and the move are gone for an order number.
    let actions = rig.get("/whatsapps/actions?alias=line-2").await.text();
    assert!(
        !actions.contains("/whatsapps/orders?alias=line-2"),
        "{actions}"
    );
    assert!(!actions.contains("m=14"), "{actions}");
}

/// The fields that confirm what the window that asks showed: the confirmation and its bound.
fn confirmation(page: &str) -> String {
    let start = page
        .find("name=\"bound\" value=\"")
        .map(|at| at + "name=\"bound\" value=\"".len())
        .expect("the window that asks carries its bound");
    let length = page[start..].find('"').expect("the end of the value");
    format!("&confirmed=1&bound={}", &page[start..start + length])
}

/// The value of the hidden field `telephones` of the window that asks, as the browser sends it
/// back. The telephones hold no character that is escaped, so the text is read as it is.
fn carried_telephones(page: &str) -> String {
    let start = page
        .find("name=\"telephones\" value=\"")
        .map(|at| at + "name=\"telephones\" value=\"".len())
        .expect("the hidden field of the telephones");
    let length = page[start..].find('"').expect("the end of the value");
    page[start..start + length].to_owned()
}

#[tokio::test]
async fn a_list_typed_one_per_line_survives_the_window_that_asks_whatever_the_line_break() {
    // A browser sends the breaks of a textarea as CR LF; a script or a paste may send a bare LF
    // or a bare CR. The window that asks carries the list back in a hidden field: no break may
    // turn into the replacement character on the way.
    for (name, brk) in [("CR LF", "\r\n"), ("LF", "\n"), ("CR", "\r")] {
        let (rig, hermes) = ready().await;
        let typed = (101..105).map(plus).collect::<Vec<_>>().join(brk);
        let body = |telephones: &str, extra: &str| {
            format!(
                "alias=line-2&role=orders&hermes={}&telephones={}{extra}",
                enc(&hermes),
                enc(telephones)
            )
        };
        let asked = rig.post("/whatsapps/role", &body(&typed, "")).await;
        assert_eq!(asked.status, 200, "{name}: {}", asked.text());
        let carried = carried_telephones(&asked.text());
        assert!(!carried.contains('\u{FFFD}'), "{name}: {carried:?}");
        assert!(!carried.contains('\r'), "{name}: {carried:?}");
        assert_eq!(carried.lines().count(), 4, "{name}: {carried:?}");
        assert_eq!(role_of(&rig, "line-2").await, ("public".to_owned(), 0));

        // The answer: what the page carried goes back, and the whole list is written.
        let saved = rig
            .post(
                "/whatsapps/role",
                &body(&carried, &confirmation(&asked.text())),
            )
            .await;
        assert_eq!(saved.status, 303, "{name}: {}", saved.text());
        assert_eq!(
            role_of(&rig, "line-2").await,
            ("orders".to_owned(), 4),
            "{name}"
        );
    }
}

#[tokio::test]
async fn the_window_again_after_a_refusal_or_go_back_shows_the_list_without_replacement_characters()
{
    let (rig, hermes) = ready().await;
    let typed = [plus(101), "0000 0013".to_owned(), plus(103)].join("\r\n");
    let body = |extra: &str| {
        format!(
            "alias=line-2&role=orders&hermes={}&telephones={}{extra}",
            enc(&hermes),
            enc(&typed)
        )
    };
    let refused = rig.post("/whatsapps/role", &body("")).await;
    assert_eq!(refused.status, 422, "{}", refused.text());
    let back = rig.post("/whatsapps/role", &body("&back=1")).await;
    assert_eq!(back.status, 200, "{}", back.text());
    for page in [refused.text(), back.text()] {
        assert!(!page.contains('\u{FFFD}'), "{page}");
        assert!(page.contains(&plus(103)), "{page}");
    }
    assert_eq!(role_of(&rig, "line-2").await, ("public".to_owned(), 0));
}

#[tokio::test]
async fn a_line_that_is_not_a_telephone_and_a_list_over_16_write_nothing() {
    let (rig, hermes) = ready().await;
    let bad = rig
        .post(
            "/whatsapps/role",
            &form(
                "line-2",
                "orders",
                &hermes,
                &[plus(101), "0000 0013".to_owned()],
                "&confirmed=1",
            ),
        )
        .await;
    assert_eq!(bad.status, 422, "{}", bad.text());
    let text = bad.text();
    assert!(text.contains("Line 2"), "{text}");
    assert!(
        text.contains("is not a telephone: start with + and the country code."),
        "{text}"
    );
    let many: Vec<String> = (100..117).map(plus).collect();
    let over = rig
        .post(
            "/whatsapps/role",
            &form("line-2", "orders", &hermes, &many, "&confirmed=1"),
        )
        .await;
    assert_eq!(over.status, 422, "{}", over.text());
    assert!(over.text().contains("17 of 16: remove 1."));
    assert_eq!(role_of(&rig, "line-2").await, ("public".to_owned(), 0));
}

#[tokio::test]
async fn an_official_number_cannot_take_orders_and_says_r1() {
    let mv = crate::official::move_rig().await;
    mv.ready().await;
    let world = &mv.rig.world;
    world
        .fixture
        .admin
        .official_register_and_move(
            &world.vault,
            &*mv.meta,
            "balcao",
            crate::official::MOVED_ID,
            crate::official::PIN,
            false,
            world.now(),
        )
        .await
        .unwrap();
    let agent = Named {
        name: world.fixture.approved().await.0,
    };
    world
        .fixture
        .admin
        .access_grant(&agent.name, "balcao", all_verbs(), world.now())
        .await
        .unwrap();
    // The window offers Orders as not available, and says why.
    let window = mv.rig.get("/whatsapps/role?alias=balcao").await.text();
    assert!(window.contains(R1), "{window}");
    assert!(window.contains("disabled"), "{window}");
    // A form that asks anyway is refused with the same sentence, and nothing is written.
    let asked = mv
        .rig
        .post(
            "/whatsapps/role",
            &form(
                "balcao",
                "orders",
                &agent.name,
                &[plus(101)],
                "&confirmed=1",
            ),
        )
        .await;
    assert_eq!(asked.status, 409, "{}", asked.text());
    assert!(asked.text().contains(R1), "{}", asked.text());
    // Public service stays chosen, and Orders stays off and unchecked, after the refusal.
    let refused = asked.text();
    assert!(
        refused.contains("name=\"role\" value=\"public\" checked"),
        "{refused}"
    );
    assert!(
        !refused.contains("name=\"role\" value=\"orders\" checked"),
        "{refused}"
    );
    // The Actions window of an official number offers the Role first: the way to this window.
    let actions = mv.rig.get("/whatsapps/actions?alias=balcao").await.text();
    let role = actions
        .find("/whatsapps/role?alias=balcao")
        .expect("the Role action of an official number");
    let replace = actions.find("m=4&amp;replace=1").expect("Replace keys");
    assert!(role < replace, "Role comes first: {actions}");
    assert!(actions.contains("Public service"), "{actions}");
    assert_eq!(role_of(&mv.rig, "balcao").await, ("public".to_owned(), 0));
}

#[tokio::test]
async fn the_move_chooser_shows_an_order_number_with_r2_and_the_move_check_refuses_it() {
    let mv = crate::official::move_rig().await;
    mv.ready().await;
    let world = &mv.rig.world;
    let agent = Named {
        name: world.fixture.approved().await.0,
    };
    world
        .fixture
        .admin
        .access_grant(&agent.name, "balcao", all_verbs(), world.now())
        .await
        .unwrap();
    world
        .fixture
        .admin
        .number_role_set(
            &world.vault,
            "balcao",
            NumberRole::Orders,
            Some(&agent.name),
            &[plus(101)],
            world.now(),
        )
        .await
        .unwrap();
    let r2 = format!(
        "balcao takes orders for {}. Set it to Public service before moving it to the official API. Nothing was changed.",
        agent.name
    );
    let chooser = mv.rig.get("/whatsapps/official?m=14&p=move").await.text();
    assert!(chooser.contains(&r2), "{chooser}");
    assert!(chooser.contains("aria-disabled=\"true\""), "{chooser}");
    let checked = mv
        .rig
        .post("/whatsapps/official/move-check", "alias=balcao")
        .await;
    assert_eq!(checked.status, 422, "{}", checked.text());
    assert!(checked.text().contains(&r2), "{}", checked.text());
    assert_eq!(
        mv.meta
            .seen()
            .iter()
            .filter(|s| s.target.contains("/register"))
            .count(),
        0
    );
}

#[tokio::test]
async fn orders_to_public_clears_the_list_at_once_and_says_so() {
    let (rig, hermes) = ready().await;
    let list = [plus(101), plus(102)];
    let asked = rig
        .post(
            "/whatsapps/role",
            &form("line-2", "orders", &hermes, &list, ""),
        )
        .await
        .text();
    let saved = rig
        .post(
            "/whatsapps/role",
            &form("line-2", "orders", &hermes, &list, &confirmation(&asked)),
        )
        .await;
    assert_eq!(saved.status, 303);
    // The window warns what Public does, when it is chosen over an order number.
    let window = rig
        .post(
            "/whatsapps/role",
            &form("line-2", "public", &hermes, &list, "&back=1"),
        )
        .await
        .text();
    assert!(
        window.contains(&format!(
            "From now on every message on line-2 is data again, and its list of telephones is cleared. Order conversations already in {hermes} stay there."
        )),
        "{window}"
    );
    // Public service asks first: the number, what changes and the sentence of what Public does.
    // Nothing is written before the answer.
    let asked = rig
        .post(
            "/whatsapps/role",
            &form("line-2", "public", &hermes, &list, ""),
        )
        .await;
    assert_eq!(asked.status, 200, "{}", asked.text());
    let asked_text = asked.text();
    assert!(asked_text.contains("none yet"), "{asked_text}");
    assert!(asked_text.contains("id=\"c-body\""), "{asked_text}");
    assert_eq!(role_of(&rig, "line-2").await, ("orders".to_owned(), 2));
    let done = rig
        .post(
            "/whatsapps/role",
            &form(
                "line-2",
                "public",
                &hermes,
                &list,
                &confirmation(&asked_text),
            ),
        )
        .await;
    assert_eq!(done.status, 303, "{}", done.text());
    assert_eq!(role_of(&rig, "line-2").await, ("public".to_owned(), 0));
    let after = rig.get(done.header("location").unwrap()).await.text();
    assert!(
        after.contains(
            "Saved. line-2 serves the public: every message is data again, and its list is cleared."
        ),
        "{after}"
    );
}

#[tokio::test]
async fn the_role_window_and_the_question_speak_the_nine_languages() {
    let (rig, hermes) = ready().await;
    let list = [plus(101)];
    let body = form("line-2", "orders", &hermes, &list, "");
    let mut asked_pages = Vec::new();
    for tag in ["en", "pt-BR", "es", "fr", "de", "ru", "hi", "zh-CN", "ja"] {
        let cookie = format!("{}; arauto-panel-lang={tag}", rig.cookie);
        let window = rig
            .browser
            .get("/whatsapps/role?alias=line-2", Some(&cookie))
            .await;
        assert_eq!(window.status, 200, "{tag}");
        let asked = rig
            .browser
            .post("/whatsapps/role", Some(&cookie), &body)
            .await;
        assert_eq!(asked.status, 200, "{tag}: {}", asked.text());
        let text = asked.text();
        // The hints the script of the window rewrites carry their template in an attribute.
        let mut shown = String::new();
        let mut rest = text.as_str();
        while let Some(at) = rest.find("data-say=\"") {
            shown.push_str(&rest[..at]);
            let after = &rest[at + "data-say=\"".len()..];
            rest = after.find('"').map_or("", |end| &after[end + 1..]);
        }
        shown.push_str(rest);
        assert!(
            !shown.contains("{hermes}") && !shown.contains("{alias}"),
            "{tag}: a placeholder is left"
        );
        assert!(text.contains(&hermes), "{tag}");
        asked_pages.push((tag, text));
    }
    // pt-BR is the sentence the user approved, byte for byte.
    let pt = &asked_pages[1].1;
    assert!(pt.contains(&S2_PT.replace("{h}", &hermes)), "{pt}");
    assert!(
        pt.contains(&format!("Fazer line-2 receber ordens para {hermes}?")),
        "{pt}"
    );
    assert!(
        pt.contains(&format!("Sim, receber ordens para {hermes}")),
        "{pt}"
    );
    // Every other language has its own sentence, not the English one.
    let english = S2.replace("{h}", &hermes);
    for (tag, page) in &asked_pages[2..] {
        assert!(!page.contains(&english), "{tag} says S2 in English");
    }
    let _ = NumberAlias::parse("line-2").unwrap();
    let _ = NumberRole::Public;
    let _ = R1;
}

// ------------------------------------------------------------------------------ both uses

async fn steps_of(rig: &Rig) -> bool {
    sqlx::query_scalar("SELECT show_steps FROM number WHERE alias = 'line-2'")
        .fetch_one(rig.world.hub().pool())
        .await
        .unwrap()
}

/// Sets `line-2` to both uses with `list`, through the window and its question.
async fn make_both(rig: &Rig, hermes: &str, list: &[String]) {
    let asked = rig
        .post("/whatsapps/role", &form("line-2", "both", hermes, list, ""))
        .await
        .text();
    let saved = rig
        .post(
            "/whatsapps/role",
            &form("line-2", "both", hermes, list, &confirmation(&asked)),
        )
        .await;
    assert_eq!(saved.status, 303, "{}", saved.text());
}

#[tokio::test]
async fn both_uses_ask_with_the_risk_sentence_s4_and_the_saved_line_says_it() {
    let (rig, hermes) = ready().await;
    let list = [plus(101), plus(102)];
    let asked = rig
        .post(
            "/whatsapps/role",
            &form("line-2", "both", &hermes, &list, "&steps=1"),
        )
        .await;
    assert_eq!(asked.status, 200, "{}", asked.text());
    let text = asked.text();
    assert!(
        text.contains(&format!(
            "Make line-2 serve the public and take orders for {hermes}?"
        )),
        "{text}"
    );
    assert!(
        text.contains(&format!(
            "Yes, serve the public and take orders for {hermes}"
        )),
        "{text}"
    );
    assert!(
        text.contains(&format!(
            "Every message from a telephone on this list becomes an order for {hermes}, which acts on it with the tools it has. Everyone else who writes to this number is served by the same Hermes, as the public. A wrong telephone gives orders to a stranger. Only {hermes} can use this number while it takes orders."
        )),
        "{text}"
    );
    assert_eq!(role_of(&rig, "line-2").await, ("public".to_owned(), 0));
    let saved = rig
        .post(
            "/whatsapps/role",
            &form(
                "line-2",
                "both",
                &hermes,
                &list,
                &format!("&steps=1{}", confirmation(&text)),
            ),
        )
        .await;
    assert_eq!(saved.status, 303, "{}", saved.text());
    assert_eq!(role_of(&rig, "line-2").await, ("both".to_owned(), 2));
    assert!(steps_of(&rig).await, "the steps were saved with the role");
    let after = rig.get(saved.header("location").unwrap()).await.text();
    assert!(
        after.contains(&format!(
            "Saved. line-2 serves the public and takes orders for {hermes}. Telephones on the list: 2."
        )),
        "{after}"
    );
    assert!(after.contains("Shows steps"), "{after}");
    // "Show steps" alone asks nothing: it is saved at once and audited.
    let off = rig
        .post(
            "/whatsapps/role",
            &form("line-2", "both", &hermes, &list, ""),
        )
        .await;
    assert_eq!(off.status, 303, "{}", off.text());
    assert!(!steps_of(&rig).await);
    let audited: i64 =
        sqlx::query_scalar("SELECT count(*) FROM audit WHERE action = 'number.steps_changed'")
            .fetch_one(rig.world.hub().pool())
            .await
            .unwrap();
    assert_eq!(audited, 2);
}

#[tokio::test]
async fn both_to_orders_and_both_to_public_ask_with_what_changes() {
    let (rig, hermes) = ready().await;
    let list = [plus(101), plus(102)];
    make_both(&rig, &hermes, &list).await;
    // Both to orders only.
    let asked = rig
        .post(
            "/whatsapps/role",
            &form("line-2", "orders", &hermes, &list, ""),
        )
        .await;
    let text = asked.text();
    assert_eq!(asked.status, 200, "{text}");
    assert!(
        text.contains("From now on only the telephones on the list are answered on line-2. Anyone else gets no reply and wakes nobody."),
        "{text}"
    );
    assert!(
        text.contains(&format!("Yes, take orders for {hermes}")),
        "{text}"
    );
    // Both to public: the facts and the sentence, then "Save".
    let asked = rig
        .post(
            "/whatsapps/role",
            &form("line-2", "public", &hermes, &list, ""),
        )
        .await;
    let text = asked.text();
    assert_eq!(asked.status, 200, "{text}");
    assert!(text.contains("Role of line-2"), "{text}");
    assert!(text.contains("none yet"), "{text}");
    assert_eq!(role_of(&rig, "line-2").await, ("both".to_owned(), 2));
}

#[tokio::test]
async fn steps_on_a_number_that_takes_no_orders_are_refused_and_nothing_is_written() {
    let (rig, hermes) = ready().await;
    let refused = rig
        .post(
            "/whatsapps/role",
            &form("line-2", "public", &hermes, &[], "&steps=1"),
        )
        .await;
    assert_eq!(refused.status, 409, "{}", refused.text());
    assert!(
        refused
            .text()
            .contains("Only a number that takes orders can show steps. Nothing was changed."),
        "{}",
        refused.text()
    );
    assert_eq!(role_of(&rig, "line-2").await, ("public".to_owned(), 0));
}

#[tokio::test]
async fn another_hermes_on_a_number_that_takes_orders_is_refused_before_any_confirm() {
    let (rig, hermes) = ready().await;
    let list = [plus(101)];
    make_both(&rig, &hermes, &list).await;
    let other = rig.world.fixture.approved().await.0;
    for role in ["both", "orders"] {
        let refused = rig
            .post("/whatsapps/role", &form("line-2", role, &other, &list, ""))
            .await;
        assert_eq!(refused.status, 409, "{}", refused.text());
        let text = refused.text();
        assert!(text.contains("Refused"), "{text}");
        // What the chosen Hermes lacks, not that the Hermes of the number has access.
        assert!(
            text.contains(&format!(
                "{other} needs Read, Send and Be woken on line-2 to take orders there. Missing: Read, Send, Be woken. Nothing was changed."
            )),
            "{text}"
        );
        assert!(!text.contains("also has access"), "{text}");
        assert!(!text.contains("name=\"confirmed\""), "no confirm: {text}");
        assert_eq!(role_of(&rig, "line-2").await, ("both".to_owned(), 1));
    }
}

#[tokio::test]
async fn the_question_to_public_names_no_hermes_when_the_one_of_the_number_is_gone() {
    for (role, said) in [
        ("orders", "Orders: no Hermes"),
        ("both", "Public service and orders: no Hermes"),
    ] {
        let (rig, hermes) = ready().await;
        let list = [plus(101)];
        let asked = rig
            .post("/whatsapps/role", &form("line-2", role, &hermes, &list, ""))
            .await
            .text();
        let saved = rig
            .post(
                "/whatsapps/role",
                &form("line-2", role, &hermes, &list, &confirmation(&asked)),
            )
            .await;
        assert_eq!(saved.status, 303, "{}", saved.text());
        rig.world
            .fixture
            .admin
            .hermes_remove(&hermes, rig.world.now())
            .await
            .unwrap();
        let text = rig
            .post(
                "/whatsapps/role",
                &form("line-2", "public", &hermes, &list, ""),
            )
            .await
            .text();
        assert!(
            text.contains(&format!("<dd>{said}<span class=\"arrow\">")),
            "{text}"
        );
    }
}

/// Save stays off while the window says what is saved: the script is given what that is, and
/// reads it.
#[tokio::test]
async fn the_role_window_gives_the_script_what_is_saved() {
    let (rig, hermes) = ready().await;
    let list = [plus(101), plus(102)];
    make_both(&rig, &hermes, &list).await;
    let window = rig.get("/whatsapps/role?alias=line-2").await.text();
    assert!(
        window.contains(&format!(
            "data-cur=\"both\" data-official=\"0\" data-cur-hermes=\"{hermes}\" data-cur-steps=\"0\" data-cur-list=\"{}\n{}\"",
            plus(101),
            plus(102)
        )),
        "{window}"
    );
    let script = rig.get("/assets/panel.js").await.text();
    for name in ["data-cur-hermes", "data-cur-steps", "data-cur-list"] {
        assert!(script.contains(name), "{name}");
    }
    assert!(script.contains("steps.addEventListener('change', update)"));
}

#[tokio::test]
async fn the_window_offers_the_telephones_of_the_hermes_tab_only_on_an_empty_list() {
    use arauto_hub::admin::orders::OrdersEdit;
    let (rig, hermes) = ready().await;
    // The record of the Hermes names two telephones that give it orders.
    let edit = OrdersEdit {
        takes_orders_on: Some(Some(plus(900))),
        self_chat: false,
        orders_from: Some(vec![plus(111), plus(112)]),
        outside_whatsapp: false,
    };
    rig.world
        .fixture
        .admin
        .hermes_orders_set(&rig.world.vault, &hermes, &edit, rig.world.now())
        .await
        .unwrap();
    let window = rig.get("/whatsapps/role?alias=line-2").await.text();
    assert!(
        window.contains(&format!("data-prefill=\"{}", plus(111))),
        "{window}"
    );
    // Opening the window writes nothing.
    assert_eq!(role_of(&rig, "line-2").await, ("public".to_owned(), 0));
    // A saved list is never refilled: once the number has one, the offer is gone.
    make_both(&rig, &hermes, &[plus(101)]).await;
    let again = rig.get("/whatsapps/role?alias=line-2").await.text();
    assert!(!again.contains("data-prefill"), "{again}");
}

#[tokio::test]
async fn a_waha_number_offers_the_three_roles() {
    let (rig, _hermes) = ready().await;
    let page = rig.get("/whatsapps/role?alias=line-2").await.text();
    for value in ["public", "orders", "both"] {
        assert!(
            page.contains(&format!("name=\"role\" value=\"{value}\"")),
            "{page}"
        );
    }
    assert!(
        !page.contains("disabled aria-describedby=\"r-r1\""),
        "{page}"
    );
}

/// A connector older than the option "Show steps" is told so on the page of the Hermes, with
/// the approved sentence; orders go on as before.
#[tokio::test]
async fn a_connector_older_than_the_steps_gets_the_hint_to_reconnect() {
    use arauto_testkit::device::Faults;
    let rig = rig().await;
    rig.world.connected("line-2", &phone(1)).await;
    let (name, device) = rig.world.fixture.approved().await;
    let session = device
        .speaking((1, 5))
        .channel(Faults::default())
        .await
        .unwrap()
        .session()
        .unwrap();
    rig.world
        .fixture
        .admin
        .access_grant(&name, "line-2", all_verbs(), rig.world.now())
        .await
        .unwrap();
    make_both(&rig, &name, &[plus(101)]).await;
    let sentence = format!(
        "Reconnect {name} to show steps on line-2: its connector is older than this option."
    );
    let before = rig.get("/").await.text();
    assert!(!before.contains(&sentence), "the steps are off: {before}");
    rig.world
        .fixture
        .admin
        .number_steps_set("line-2", Some(true), rig.world.now())
        .await
        .unwrap();
    let page = rig.get("/").await.text();
    assert!(page.contains(&sentence), "{page}");
    drop(session);
}

/// The two ways of saying who gives orders never name the same number, from the screens too.
#[tokio::test]
async fn the_panel_refuses_both_directions_of_the_exclusion() {
    async fn named(rig: &Rig) -> i64 {
        sqlx::query_scalar("SELECT count(*) FROM hermes_whatsapp_phone")
            .fetch_one(rig.world.hub().pool())
            .await
            .unwrap()
    }
    let record = |hermes: &str| {
        format!("name={hermes}&source=list&takes_other=&from=&takes=number%3Aline-2")
    };
    // A number with a role: no record names it.
    let (rig, hermes) = ready().await;
    make_both(&rig, &hermes, &[plus(101)]).await;
    for extra in ["", "&confirmed=1"] {
        let answer = rig
            .post("/hermes/whatsapp", &format!("{}{extra}", record(&hermes)))
            .await;
        assert_ne!(answer.status, 303, "{}", answer.text());
        assert_eq!(named(&rig).await, 0);
    }
    // A number a record names: it takes no orders.
    let (rig, hermes) = ready().await;
    for extra in ["", "&confirmed=1"] {
        rig.post("/hermes/whatsapp", &format!("{}{extra}", record(&hermes)))
            .await;
    }
    assert!(named(&rig).await > 0, "the record was written");
    let list = [plus(101)];
    let asked = rig
        .post(
            "/whatsapps/role",
            &form("line-2", "both", &hermes, &list, ""),
        )
        .await;
    let page = asked.text();
    assert!(
        !page.contains("name=\"bound\""),
        "a confirm was drawn: {page}"
    );
    assert_eq!(role_of(&rig, "line-2").await, ("public".to_owned(), 0));
}

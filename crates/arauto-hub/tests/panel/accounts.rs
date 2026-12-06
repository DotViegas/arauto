//! More than one official account in the panel (decision 0061): the window of the accounts, the
//! name of a new account, the Actions window and the removal of one, every route refusing an
//! account of another organization, the choice of the last stage with the count of each way, the
//! list with its tags and counters, and the line of the account in the Actions of a number.
//!
//! Meta is the fake of the kit, the engine is the fake engine, and every telephone is fiction.

use arauto_hub::admin::render::meta as report;
use arauto_testkit::meta::{Phone, add_number_to_account, create_account, set_up_second_account};
use uuid::Uuid;

use crate::official::{MOVED_ID, PIN, move_rig};
use crate::{audited, rows};

/// The phone number id of the new number the tests add, as the fake Meta has it.
const NEW_ID: &str = "900800700602";

/// The phone number id of a number the hub already has, as the fake Meta has it.
const HELD_ID: &str = "900800700603";

/// The telephone Meta shows for [`NEW_ID`].
const NEW_PHONE: &str = "+1 555-010-0102";

/// An account name of the longest length, as a long one wraps in the list.
const LONG: &str = "a-very-long-name-of-an-account-x";

/// The engine of the account `name`.
async fn engine_of(rig: &crate::numbers::Rig, name: &str) -> Uuid {
    sqlx::query_scalar("SELECT engine_id FROM engine_meta WHERE account_name = $1")
        .bind(name)
        .fetch_one(&rig.world.fixture.pool)
        .await
        .unwrap()
}

/// How many accounts the hub has.
async fn accounts(rig: &crate::numbers::Rig) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM engine_meta")
        .fetch_one(&rig.world.fixture.pool)
        .await
        .unwrap()
}

/// What the hub keeps of every account, as text.
async fn kept(rig: &crate::numbers::Rig) -> String {
    rows(&rig.world.fixture, "engine_meta").await.join("\n")
}

/// A hub with the fake Meta, the fake engine and the accounts `names` (nothing set in them).
async fn with_accounts(names: &[&str]) -> crate::official::MoveRig {
    let rig = move_rig().await;
    for name in names {
        create_account(
            &rig.rig.world.fixture,
            &rig.rig.world.vault,
            name,
            rig.rig.world.now(),
        )
        .await;
    }
    rig
}

/// The account `name`, with the ids and keys of the second account of Meta set: it can take a
/// number.
async fn keyed(rig: &crate::numbers::Rig, name: &str) -> Uuid {
    set_up_second_account(&rig.world.fixture, &rig.world.vault, name, rig.world.now()).await
}

#[tokio::test]
async fn the_window_of_the_accounts_lists_each_one_with_its_state_numbers_and_next_step() {
    // No account yet: the window has nothing to list, so it goes to the guide.
    let rig = with_accounts(&[]).await;
    let none = rig.rig.get("/whatsapps/official/accounts").await;
    assert_eq!(none.status, 303);
    assert_eq!(none.header("location"), Some("/whatsapps/official"));
    let away = rig
        .rig
        .browser
        .get("/whatsapps/official/accounts", None)
        .await;
    assert_eq!(away.status, 303);
    assert_eq!(away.header("location"), Some("/sign-in"));

    // The first account is set up; the second one is only named.
    rig.ready().await;
    create_account(
        &rig.rig.world.fixture,
        &rig.rig.world.vault,
        "branch",
        rig.rig.world.now(),
    )
    .await;
    let main = engine_of(&rig.rig, "main").await;
    add_number_to_account(
        &rig.rig.world.fixture,
        &rig.rig.world.vault,
        main,
        "counter",
        "15550100101",
        "900800700699",
        rig.rig.world.now(),
    )
    .await;
    let seen = rig.meta.seen().len();

    let window = rig.rig.get("/whatsapps/official/accounts").await;
    assert_eq!(window.status, 200, "{}", window.text());
    let page = window.text();
    assert!(page.contains("Official accounts"), "{page}");
    assert!(page.contains("<span class=\"name\">main</span>"), "{page}");
    assert!(
        page.contains("<span class=\"name\">branch</span>"),
        "{page}"
    );
    // The state of each, the mission to go on at, and the count of numbers.
    assert!(page.contains("Ready"), "{page}");
    assert!(page.contains("Setting up"), "{page}");
    assert!(page.contains("Mission 1 of 17"), "{page}");
    assert!(page.contains("Numbers"), "{page}");
    // What to do next: a ready account takes a number, one being set up goes on.
    assert!(page.contains("Add a number"), "{page}");
    assert!(
        page.contains("href=\"/whatsapps/official?m=14&amp;a=main\""),
        "{page}"
    );
    assert!(page.contains("Continue setup"), "{page}");
    assert!(
        page.contains("href=\"/whatsapps/official?m=1&amp;a=branch\""),
        "{page}"
    );
    assert!(
        page.contains("href=\"/whatsapps/official/accounts/actions?a=main\""),
        "{page}"
    );
    assert!(page.contains("Set up another Meta account"), "{page}");
    assert!(page.contains("href=\"/whatsapps/official?m=0\""), "{page}");
    // The list stays under it, and the window is where "Connect WhatsApp (official · Meta)" goes.
    let list = rig.rig.get("/whatsapps").await.text();
    assert!(
        list.contains("id=\"open-official\" href=\"/whatsapps/official/accounts\""),
        "{list}"
    );
    assert_eq!(rig.meta.seen().len(), seen, "a page asked Meta");
}

#[tokio::test]
async fn a_new_account_is_named_and_a_bad_or_taken_name_saves_nothing() {
    let rig = with_accounts(&["main"]).await;
    // Mission 0 with an account already there asks for the name of another.
    let asked = rig.rig.get("/whatsapps/official?m=0").await.text();
    assert!(asked.contains("Name this account"), "{asked}");
    assert!(asked.contains("Account name"), "{asked}");
    assert!(
        asked.contains("action=\"/whatsapps/official/name\""),
        "{asked}"
    );
    assert!(
        asked.contains("Lowercase letters, digits, hyphen and underscore, up to 32"),
        "{asked}"
    );
    assert_eq!(accounts(&rig.rig).await, 1);

    // A name that is no name: refused with its sentence, nothing made.
    for bad in [
        "Branch+Office",
        "branch.office",
        "-branch",
        "a%00b",
        "x".repeat(33).as_str(),
    ] {
        let refused = rig
            .rig
            .post("/whatsapps/official/name", &format!("m=0&name={bad}"))
            .await;
        assert_eq!(refused.status, 422, "{bad}: {}", refused.text());
        assert!(
            refused.text().contains(
                "Use only lowercase letters, digits, hyphen and underscore. Nothing was saved."
            ),
            "{bad}: {}",
            refused.text()
        );
        assert!(refused.header("location").is_none());
    }
    assert_eq!(accounts(&rig.rig).await, 1);

    // A badly formatted name keeps what was typed, escaped, as the taken name does.
    let typed = rig
        .rig
        .post(
            "/whatsapps/official/name",
            "m=0&name=Second+%3Cb%3E+account!",
        )
        .await
        .text();
    assert!(
        typed.contains("value=\"Second &lt;b&gt; account!\""),
        "{typed}"
    );
    assert!(!typed.contains("<b> account"), "{typed}");
    assert!(
        typed.contains("aria-describedby=\"f-name-h f-name-r\""),
        "{typed}"
    );
    // The field and Save share one row, in the form class the older missions use.
    assert!(
        typed.contains("<form class=\"m-sec\" method=\"post\" action=\"/whatsapps/official/name\""),
        "{typed}"
    );
    assert_eq!(accounts(&rig.rig).await, 1);

    // A name an account has: refused, and the answer names it.
    let taken = rig
        .rig
        .post("/whatsapps/official/name", "m=0&name=main")
        .await;
    assert_eq!(taken.status, 422, "{}", taken.text());
    assert!(
        taken
            .text()
            .contains("The name main is already used by another account. Nothing was saved."),
        "{}",
        taken.text()
    );
    assert_eq!(accounts(&rig.rig).await, 1);

    // A good name makes the account, with nothing of the other one in it, and goes on.
    let made = rig
        .rig
        .post("/whatsapps/official/name", "m=0&name=+branch+")
        .await;
    assert_eq!(made.status, 303, "{}", made.text());
    assert_eq!(
        made.header("location"),
        Some("/whatsapps/official?m=0&a=branch")
    );
    assert_eq!(accounts(&rig.rig).await, 2);
    let saved = rig.rig.get("/whatsapps/official?m=0&a=branch").await.text();
    assert!(
        saved.contains("Saved. This account is called branch."),
        "{saved}"
    );
    assert!(
        saved.contains("Official account · branch"),
        "the title names the account: {saved}"
    );
    assert!(
        saved.contains("href=\"/whatsapps/official?m=1&amp;a=branch\""),
        "the next mission keeps the account: {saved}"
    );
    // The second account is the same name again: now it is taken.
    let again = rig
        .rig
        .post("/whatsapps/official/name", "m=0&name=branch")
        .await;
    assert_eq!(again.status, 422);
    assert_eq!(accounts(&rig.rig).await, 2);
    assert!(audited(&rig.rig.world.fixture, "engine.configured").await >= 1);
    // No key, no id and no secret of the first account is in the second.
    let branch: String = sqlx::query_scalar(
        "SELECT row_to_json(t)::text FROM engine_meta t WHERE account_name = 'branch'",
    )
    .fetch_one(&rig.rig.world.fixture.pool)
    .await
    .unwrap();
    assert!(branch.contains("\"business_id\":null"), "{branch}");
    assert!(branch.contains("\"access_key_enc\":null"), "{branch}");
    assert!(rig.meta.seen().is_empty(), "naming asked Meta");
}

#[tokio::test]
async fn naming_a_new_account_shows_no_mission_done_from_the_other_account() {
    let rig = with_accounts(&[]).await;
    rig.ready().await;
    // The only account has a template approved: its pip 13 is done.
    let own = rig.rig.get("/whatsapps/official?m=14").await.text();
    assert!(
        own.contains("Mission 13: Have a template approved · done"),
        "{own}"
    );
    // The account still to be named has nothing done, whatever the other one has.
    let asked = rig.rig.get("/whatsapps/official?m=0").await.text();
    assert!(asked.contains("Name this account"), "{asked}");
    assert!(!asked.contains("· done"), "{asked}");
    assert!(!asked.contains("class=\"done"), "{asked}");
    // Nor after a bad name.
    let refused = rig
        .rig
        .post("/whatsapps/official/name", "m=0&name=Not+a+name")
        .await
        .text();
    assert!(!refused.contains("· done"), "{refused}");
}

#[tokio::test]
async fn the_test_number_of_another_account_is_refused_and_nothing_is_saved() {
    let rig = with_accounts(&["main", "branch"]).await;
    // The test number of the first account (the phone number id of the fake Meta).
    let first = arauto_testkit::meta::PHONE_NUMBER_ID;
    let other = arauto_testkit::meta::second::PHONE_NUMBER_ID;
    let saved = rig
        .rig
        .post(
            "/whatsapps/official/ids",
            &format!("m=3&a=main&phone_number={first}"),
        )
        .await;
    assert_eq!(saved.status, 303, "{}", saved.text());
    // The second account has its portfolio and app, so the guide shows its mission 3.
    for body in [
        format!(
            "m=1&a=branch&portfolio={}",
            arauto_testkit::meta::second::BUSINESS_ID
        ),
        format!("m=2&a=branch&app={}", arauto_testkit::meta::second::APP_ID),
    ] {
        let done = rig.rig.post("/whatsapps/official/ids", &body).await;
        assert_eq!(done.status, 303, "{}", done.text());
    }
    let held = rig
        .rig
        .post(
            "/whatsapps/official/ids",
            &format!("m=3&a=branch&phone_number={first}"),
        )
        .await;
    assert_eq!(held.status, 422, "{}", held.text());
    assert!(
        held.text()
            .contains("This test number already belongs to the account main. Nothing was saved."),
        "{}",
        held.text()
    );
    assert!(
        held.text().contains(&format!("value=\"{first}\"")),
        "{}",
        held.text()
    );
    let held_by: Vec<String> =
        sqlx::query_scalar("SELECT account_name FROM engine_meta WHERE phone_number_id = $1")
            .bind(first)
            .fetch_all(&rig.rig.world.fixture.pool)
            .await
            .unwrap();
    assert_eq!(held_by, ["main"]);
    // Another test number is saved, and the account that holds one may save it again.
    for (account, id) in [("branch", other), ("main", first)] {
        let again = rig
            .rig
            .post(
                "/whatsapps/official/ids",
                &format!("m=3&a={account}&phone_number={id}"),
            )
            .await;
        assert_eq!(again.status, 303, "{account}: {}", again.text());
    }
}

#[tokio::test]
async fn an_account_with_numbers_cannot_be_removed_and_one_without_is_removed_by_its_typed_name() {
    let rig = with_accounts(&["branch"]).await;
    let outpost = keyed(&rig.rig, "outpost").await;
    add_number_to_account(
        &rig.rig.world.fixture,
        &rig.rig.world.vault,
        outpost,
        "counter",
        "15550100101",
        "900800700699",
        rig.rig.world.now(),
    )
    .await;

    // With a number: the Actions say why not, and nothing leads to the question.
    let actions = rig
        .rig
        .get("/whatsapps/official/accounts/actions?a=outpost")
        .await;
    assert_eq!(actions.status, 200, "{}", actions.text());
    let page = actions.text();
    assert!(page.contains("Remove account"), "{page}");
    assert!(page.contains("aria-disabled=\"true\""), "{page}");
    assert!(
        page.contains("Remove its numbers first: outpost has 1 number."),
        "{page}"
    );
    assert!(
        !page.contains("accounts/remove?a=outpost"),
        "no way to ask: {page}"
    );
    assert!(page.contains("Replace keys"), "{page}");
    assert!(page.contains("Setup guide"), "{page}");
    // Asked for the question anyway, the answer is the same Actions, never the question.
    let blocked = rig
        .rig
        .get("/whatsapps/official/accounts/remove?a=outpost")
        .await
        .text();
    assert!(
        !blocked.contains("Remove the account outpost?"),
        "{blocked}"
    );
    assert!(blocked.contains("aria-disabled=\"true\""), "{blocked}");
    // Posted anyway, with the right name: refused, and the account stays.
    let posted = rig
        .rig
        .post(
            "/whatsapps/official/accounts/remove",
            "a=outpost&typed=outpost",
        )
        .await;
    assert_eq!(posted.status, 422, "{}", posted.text());
    assert!(posted.header("location").is_none());
    assert_eq!(accounts(&rig.rig).await, 2);

    // Without numbers: a link to the question, which asks for the name.
    let actions = rig
        .rig
        .get("/whatsapps/official/accounts/actions?a=branch")
        .await
        .text();
    assert!(
        actions.contains("href=\"/whatsapps/official/accounts/remove?a=branch\""),
        "{actions}"
    );
    assert!(
        actions.contains("Asks you to type the account name."),
        "{actions}"
    );
    let question = rig
        .rig
        .get("/whatsapps/official/accounts/remove?a=branch")
        .await;
    assert_eq!(question.status, 200);
    let page = question.text();
    assert!(page.contains("Remove the account branch?"), "{page}");
    assert!(page.contains("Type the account name to confirm"), "{page}");
    assert!(page.contains("data-must-match=\"branch\""), "{page}");
    assert!(
        page.contains("Meta keeps the portfolio, the app and the Messaging account"),
        "{page}"
    );

    // The wrong name, an empty one and the name of another account remove nothing.
    for typed in ["other", "", "outpost", "Branch"] {
        let wrong = rig
            .rig
            .post(
                "/whatsapps/official/accounts/remove",
                &format!("a=branch&typed={typed}"),
            )
            .await;
        assert_eq!(wrong.status, 422, "{typed}: {}", wrong.text());
        assert!(
            wrong
                .text()
                .contains("The name typed is not the name of this account. Nothing was changed."),
            "{typed}"
        );
    }
    assert_eq!(accounts(&rig.rig).await, 2);

    // The name typed removes it, and the list says so once.
    let removed = rig
        .rig
        .post(
            "/whatsapps/official/accounts/remove",
            "a=branch&typed=branch",
        )
        .await;
    assert_eq!(removed.status, 303, "{}", removed.text());
    assert_eq!(
        removed.header("location"),
        Some("/whatsapps?removed=branch")
    );
    assert_eq!(accounts(&rig.rig).await, 1);
    assert!(!kept(&rig.rig).await.contains("branch"));
    let list = rig.rig.get("/whatsapps?removed=branch").await.text();
    assert!(list.contains("Removed the account branch."), "{list}");
    // The line is shown only for a name that is gone.
    let alive = rig.rig.get("/whatsapps?removed=outpost").await.text();
    assert!(!alive.contains("Removed the account outpost."), "{alive}");
    assert!(rig.meta.seen().is_empty(), "removing asked Meta");
}

#[tokio::test]
async fn every_route_refuses_an_account_of_another_organization() {
    let rig = with_accounts(&["main"]).await;
    // Another organization, with an account of its own.
    let pool = &rig.rig.world.fixture.pool;
    let other = Uuid::new_v4();
    let engine = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO organization (id, name, state, key_enc, created_at) \
         VALUES ($1, 'Example Company', 'active', '\\x00', 1)",
    )
    .bind(other)
    .execute(pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO engine (id, organization_id, kind, origin, config_version, created_at, \
                             changed_at) \
         VALUES ($1, $2, 'meta_cloud', 'admin', 1, 1, 1)",
    )
    .bind(engine)
    .bind(other)
    .execute(pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO engine_meta (engine_id, organization_id, account_name, api_version, \
                                  webhook_handle_enc, webhook_handle_digest, config_version, \
                                  created_at, changed_at) \
         VALUES ($1, $2, 'foreign', 'v21.0', '\\x00', decode(repeat('ab', 32), 'hex'), 1, 1, 1)",
    )
    .bind(engine)
    .bind(other)
    .execute(pool)
    .await
    .unwrap();
    let before = kept(&rig.rig).await;
    assert!(before.contains("foreign"), "{before}");

    // Every page that reads it: not found, whatever the mission.
    for path in [
        "/whatsapps/official?m=1&a=foreign",
        "/whatsapps/official?m=4&a=foreign&replace=1",
        "/whatsapps/official?m=14&a=foreign",
        "/whatsapps/official?m=14&a=foreign&p=new",
        "/whatsapps/official?m=15&a=foreign&p=move&alias=counter",
        "/whatsapps/official/accounts/actions?a=foreign",
        "/whatsapps/official/accounts/remove?a=foreign",
        "/whatsapps/official?m=1&a=Not+An+Account",
        "/whatsapps/official/accounts/actions?a=Not+An+Account",
    ] {
        let answer = rig.rig.get(path).await;
        assert_eq!(answer.status, 404, "{path}: {}", answer.text());
        assert!(!answer.text().contains("foreign"), "{path}");
    }
    // Every form that writes or asks Meta: not found, nothing written, Meta never asked.
    let pnid = MOVED_ID;
    for (path, body) in [
        ("ids", "m=1&portfolio=100200300400"),
        ("key", "m=4&key=EAAKeyOfNobody0123456789"),
        ("secret", "m=5&secret=0123456789abcdef0123456789abcdef"),
        ("check", "m=1"),
        ("verify", "m=7"),
        ("subscribe", "m=9&confirm=1&sure=on"),
        ("tick", "m=11&sure=on"),
        ("test-send", "m=8&phone=15550100101"),
        ("templates-refresh", "m=13"),
        ("alias", "m=14&alias=counter"),
        ("move-check", "alias=balcao"),
        ("move-confirm", "alias=balcao&sure=on&typed=balcao"),
        ("deleted", "alias=balcao&sure=on"),
        ("phone-check", &format!("alias=counter&pnid={pnid}")),
        ("request-code", &format!("alias=counter&pnid={pnid}")),
        (
            "verify-code",
            &format!("alias=counter&pnid={pnid}&code=123456"),
        ),
        ("register", &format!("alias=counter&pnid={pnid}&pin={PIN}")),
        (
            "answer",
            "alias=counter&chat=00000000-0000-0000-0000-000000000000",
        ),
    ] {
        let answer = rig
            .rig
            .post(
                &format!("/whatsapps/official/{path}"),
                &format!("{body}&a=foreign"),
            )
            .await;
        assert_eq!(answer.status, 404, "{path}: {}", answer.text());
    }
    let removed = rig
        .rig
        .post(
            "/whatsapps/official/accounts/remove",
            "a=foreign&typed=foreign",
        )
        .await;
    assert_eq!(removed.status, 404, "{}", removed.text());
    assert_eq!(
        kept(&rig.rig).await,
        before,
        "another organization's account changed"
    );
    assert!(rig.meta.seen().is_empty(), "a refused route asked Meta");
}

#[tokio::test]
async fn the_choice_of_the_last_stage_counts_17_for_a_new_number_and_18_for_a_move() {
    let rig = move_rig().await;
    rig.ready().await;

    // Before the choice, the guide counts 17 missions and says what is left to choose.
    let choice = rig.rig.get("/whatsapps/official?m=14").await.text();
    assert!(choice.contains("Choose how to add the number"), "{choice}");
    assert!(choice.contains("How do you add the number?"), "{choice}");
    assert!(choice.contains("A new number"), "{choice}");
    assert!(choice.contains("Move a number from WAHA"), "{choice}");
    assert!(
        choice.contains("13 done of 17 · choose how to add the number"),
        "{choice}"
    );
    assert!(!choice.contains(" of 18"), "{choice}");
    assert_eq!(choice.matches("name=\"c\"").count(), 2, "{choice}");
    assert!(choice.contains("name=\"a\" value=\"main\""), "{choice}");
    // It asks the same page again only when the admin presses a visible button, never on input.
    let form = choice.split("id=\"way-form\"").nth(1).unwrap();
    let form = form.split("</form>").next().unwrap();
    assert!(
        form.contains("<button class=\"button primary\" type=\"submit\">Next mission</button>"),
        "{form}"
    );
    assert!(!choice.contains("data-autosubmit"), "{choice}");
    // The pips after the choice do not tell a screen reader the goals of either way.
    let pips = choice.split("class=\"pips\"").nth(1).unwrap();
    let pips = pips.split("</ol>").next().unwrap();
    assert!(
        pips.contains("aria-label=\"Mission 15: Choose how to add the number · left\""),
        "{pips}"
    );
    for goal in [
        "Delete the WhatsApp account",
        "Register the number",
        "Add the number in Meta",
    ] {
        assert!(!pips.contains(goal), "{goal}: {pips}");
    }
    // Leaning to a way names its goals.
    let leaning = rig.rig.get("/whatsapps/official?m=14&c=move").await.text();
    assert!(
        leaning.contains("Mission 15: Delete the WhatsApp account on the phone"),
        "{leaning}"
    );
    let leaning = rig.rig.get("/whatsapps/official?m=14&c=new").await.text();
    assert!(
        leaning.contains("Mission 15: Add the number in Meta"),
        "{leaning}"
    );

    // A new number: 4 missions, 17 in all.
    let new = rig.rig.get("/whatsapps/official?m=14&p=new").await.text();
    assert!(new.contains("Mission 14 of 17"), "{new}");
    assert!(new.contains("Ready, and name the number"), "{new}");
    assert!(new.contains("Name the number"), "{new}");
    assert!(new.contains("Alias of the new number"), "{new}");
    let pips = new.split("class=\"pips\"").nth(1).unwrap();
    let pips = pips.split("</ol>").next().unwrap();
    assert_eq!(pips.matches("<li").count(), 17, "{pips}");
    assert!(!new.contains(" of 18"), "{new}");
    assert!(
        new.contains("Official account · main"),
        "the title names the account: {new}"
    );

    // A move: the old missions 14 to 18, counting 18.
    let moved = rig.rig.get("/whatsapps/official?m=14&p=move").await.text();
    assert!(moved.contains("Mission 14 of 18"), "{moved}");
    assert!(!moved.contains("Mission 14 of 17"), "{moved}");
    let pips = moved.split("class=\"pips\"").nth(1).unwrap();
    let pips = pips.split("</ol>").next().unwrap();
    assert_eq!(pips.matches("<li").count(), 18, "{pips}");
    assert!(
        moved.contains("m=14&amp;a=main&amp;p=move&amp;alias=balcao"),
        "{moved}"
    );

    // The count follows the way through the later missions.
    let later = rig
        .rig
        .get("/whatsapps/official?m=15&p=move&alias=balcao")
        .await
        .text();
    assert!(later.contains("Mission 15 of 18"), "{later}");
    let later = rig
        .rig
        .get("/whatsapps/official?m=16&p=new&alias=counter")
        .await
        .text();
    assert!(later.contains(" of 17"), "{later}");
    assert!(!later.contains(" of 18"), "{later}");
    assert!(
        rig.meta
            .seen()
            .iter()
            .all(|seen| !seen.target.contains("/register"))
    );
}

#[tokio::test]
async fn a_new_number_is_named_found_by_its_phone_number_id_and_registered() {
    let rig = move_rig().await;
    rig.meta.with(|state| {
        for (id, display) in [(NEW_ID, NEW_PHONE), (HELD_ID, "+1 555-010-0103")] {
            state.phones.push(Phone {
                id: id.to_owned(),
                display: display.to_owned(),
                verified_name: "Example Company".to_owned(),
                name_status: Some("APPROVED".to_owned()),
            });
        }
    });
    rig.ready().await;

    // 14: the alias. A bad one and a taken one are refused and kept nowhere.
    let bad = rig
        .rig
        .post("/whatsapps/official/alias", "m=14&p=new&alias=Counter+Desk")
        .await;
    assert_eq!(bad.status, 422, "{}", bad.text());
    let taken = rig
        .rig
        .post("/whatsapps/official/alias", "m=14&p=new&alias=balcao")
        .await;
    assert_eq!(taken.status, 422, "{}", taken.text());
    assert!(
        taken.text().contains("That alias is taken"),
        "{}",
        taken.text()
    );
    let named = rig
        .rig
        .post("/whatsapps/official/alias", "m=14&p=new&alias=counter")
        .await;
    assert_eq!(named.status, 303, "{}", named.text());
    assert_eq!(
        named.header("location"),
        Some("/whatsapps/official?m=14&a=main&p=new&alias=counter")
    );
    // Nothing was added by naming it.
    assert_eq!(rows(&rig.rig.world.fixture, "number").await.len(), 1);

    // 15: Meta's number. A phone number id that is another number's is refused, nothing changed.
    let main = engine_of(&rig.rig, "main").await;
    add_number_to_account(
        &rig.rig.world.fixture,
        &rig.rig.world.vault,
        main,
        "annex",
        "15550100199",
        HELD_ID,
        rig.rig.world.now(),
    )
    .await;
    assert_eq!(rows(&rig.rig.world.fixture, "number").await.len(), 2);
    let held = rig
        .rig
        .post(
            "/whatsapps/official/phone-check",
            &format!("m=15&p=new&alias=counter&pnid={HELD_ID}"),
        )
        .await;
    assert!(
        held.text().contains(
            "This phone number ID already belongs to another number of the hub. Nothing was changed."
        ),
        "{}",
        held.text()
    );
    assert_eq!(rows(&rig.rig.world.fixture, "number").await.len(), 2);
    let found = rig
        .rig
        .post(
            "/whatsapps/official/phone-check",
            &format!("m=15&p=new&alias=counter&pnid={NEW_ID}"),
        )
        .await;
    assert_eq!(found.status, 200, "{}", found.text());
    let page = found.text();
    assert!(page.contains("Found the number of"), "{page}");
    assert!(page.contains("counter"), "{page}");
    assert!(page.contains("Next, Arauto registers it."), "{page}");
    assert_eq!(rows(&rig.rig.world.fixture, "number").await.len(), 3);
    // The same check again changes nothing.
    let again = rig
        .rig
        .post(
            "/whatsapps/official/phone-check",
            &format!("m=15&p=new&alias=counter&pnid={NEW_ID}"),
        )
        .await;
    assert_eq!(again.status, 200);
    assert_eq!(rows(&rig.rig.world.fixture, "number").await.len(), 3);

    // 16: the register, with the PIN kept nowhere.
    let registered = rig
        .rig
        .post(
            "/whatsapps/official/register",
            &format!("m=16&p=new&alias=counter&pnid={NEW_ID}&pin={PIN}"),
        )
        .await;
    assert_eq!(registered.status, 200, "{}", registered.text());
    let page = registered.text();
    assert!(
        page.contains("Registered on Meta&#39;s platform."),
        "{page}"
    );
    assert!(
        page.contains("<b>counter</b> is on the account <b>main</b>"),
        "{page}"
    );
    assert!(!page.contains(PIN), "{page}");
    assert!(
        !rows(&rig.rig.world.fixture, "number")
            .await
            .join("\n")
            .contains(PIN)
    );
    assert_eq!(
        rig.meta
            .seen()
            .iter()
            .filter(|seen| seen.target.contains("/register"))
            .count(),
        1
    );
    // 17: waits for the message, and the list says the account.
    let last = rig
        .rig
        .get("/whatsapps/official?m=17&p=new&alias=counter")
        .await
        .text();
    assert!(last.contains("Write any word to"), "{last}");
    assert!(last.contains("Mission 17 of 17"), "{last}");
    let list = rig.rig.get("/whatsapps").await.text();
    assert!(list.contains("official · Meta · main"), "{list}");
}

#[tokio::test]
async fn the_list_tags_each_number_with_its_account_and_counts_the_accounts_by_state() {
    let rig = with_accounts(&[]).await;
    let now = rig.rig.world.now();
    // The first account is ready, the second one has keys but no checks, the third is only named.
    rig.ready().await;
    let main = engine_of(&rig.rig, "main").await;
    let branch = keyed(&rig.rig, "branch").await;
    create_account(&rig.rig.world.fixture, &rig.rig.world.vault, "outpost", now).await;
    add_number_to_account(
        &rig.rig.world.fixture,
        &rig.rig.world.vault,
        main,
        "counter",
        "15550100101",
        "900800700691",
        now,
    )
    .await;
    add_number_to_account(
        &rig.rig.world.fixture,
        &rig.rig.world.vault,
        branch,
        "annex",
        "15550100102",
        "900800700692",
        now,
    )
    .await;

    let list = rig.rig.get("/whatsapps").await.text();
    // The counters: one account ready, two being set up, none with its keys refused.
    assert!(list.contains("Meta:"), "{list}");
    assert!(list.contains("1 ready"), "{list}");
    assert!(list.contains("2 setting up"), "{list}");
    assert!(!list.contains("keys refused"), "{list}");
    // Each number says its account.
    assert!(
        list.contains("<span class=\"tag kind\">official · Meta · main</span>"),
        "{list}"
    );
    assert!(
        list.contains("<span class=\"tag kind\">official · Meta · branch</span>"),
        "{list}"
    );
    // Each account being set up has a row of Meta's test number, with the mission to go on at;
    // the ready one has none.
    assert!(list.contains("Meta test number"), "{list}");
    assert!(list.contains("Mission 1 of 17"), "{list}");
    assert!(
        list.contains("href=\"/whatsapps/official?m=1&amp;a=outpost\""),
        "{list}"
    );
    assert_eq!(list.matches("Meta test number").count(), 2, "{list}");
    assert_eq!(list.matches("id=\"open-continue\"").count(), 1, "{list}");

    // Keys Meta refused: the row says it, and the mission to redo is the one of the keys.
    sqlx::query(
        "INSERT INTO meta_setup_step (organization_id, engine_id, step, state, result_key, \
                                      checked_at) \
         SELECT organization_id, engine_id, 'access_key', 'observed_failed', \
                'access_key_refused', 1 FROM engine_meta WHERE account_name = 'outpost'",
    )
    .execute(&rig.rig.world.fixture.pool)
    .await
    .unwrap();
    let list = rig.rig.get("/whatsapps").await.text();
    assert!(list.contains("1 ready"), "{list}");
    assert!(list.contains("1 setting up"), "{list}");
    assert!(list.contains("1 with keys refused"), "{list}");
    assert!(list.contains("Keys refused"), "{list}");
    assert!(
        list.contains("href=\"/whatsapps/official?m=4&amp;a=outpost\""),
        "{list}"
    );
}

#[tokio::test]
async fn long_names_of_accounts_are_escaped_and_the_actions_of_a_number_name_its_account() {
    let rig = with_accounts(&["main"]).await;
    let long = keyed(&rig.rig, LONG).await;
    add_number_to_account(
        &rig.rig.world.fixture,
        &rig.rig.world.vault,
        long,
        "counter",
        "15550100101",
        "900800700691",
        rig.rig.world.now(),
    )
    .await;
    let list = rig.rig.get("/whatsapps").await.text();
    assert!(
        list.contains(&format!("official · Meta · {LONG}")),
        "{list}"
    );
    // The Actions window of the number has the line of the account.
    let actions = rig.rig.get("/whatsapps/actions?alias=counter").await.text();
    assert!(actions.contains("Meta account"), "{actions}");
    assert!(actions.contains(LONG), "{actions}");
    assert!(
        actions.contains(&format!("a={LONG}")),
        "its links keep the account: {actions}"
    );
}

/// O5: a form of a mission that names no account, with the mission 0 that only the form that
/// names a new account has, is refused with the answer of an account that does not exist when
/// the organization has two accounts or more: nothing is written to `main`, and Meta is never
/// asked.
#[tokio::test]
async fn a_form_with_no_account_is_refused_when_there_are_two_accounts() {
    let rig = with_accounts(&["main", "branch"]).await;
    let before = kept(&rig.rig).await;
    for (path, body) in [
        ("ids", "m=0&portfolio=100200300400"),
        ("key", "m=0&key=EAAKeyOfNobody0123456789"),
        ("secret", "m=0&secret=0123456789abcdef0123456789abcdef"),
        ("check", "m=0"),
        ("verify", "m=0"),
        ("subscribe", "m=0&confirm=1&sure=on"),
        ("tick", "m=0&sure=on"),
        ("test-send", "m=0&phone=15550100101"),
        ("templates-refresh", "m=0"),
        ("alias", "m=0&alias=counter"),
        ("phone-check", &format!("m=0&alias=counter&pnid={MOVED_ID}")),
        (
            "register",
            &format!("m=0&alias=counter&pnid={MOVED_ID}&pin={PIN}"),
        ),
    ] {
        let answer = rig
            .rig
            .post(&format!("/whatsapps/official/{path}"), body)
            .await;
        assert_eq!(answer.status, 404, "{path}: {}", answer.text());
    }
    assert_eq!(kept(&rig.rig).await, before, "a form with no account wrote");
    assert!(rig.meta.seen().is_empty(), "a refused form asked Meta");
    // The form that names a new account is the one that has none, and still works.
    let named = rig
        .rig
        .post("/whatsapps/official/name", "m=0&name=outpost")
        .await;
    assert_eq!(named.status, 303, "{}", named.text());
    assert_eq!(accounts(&rig.rig).await, 3);
}

/// The command and the panel say "ready" by one rule: the steps of the setup done and a template
/// Meta approved that this version can send (mission 13).
#[tokio::test]
async fn the_command_and_the_panel_say_ready_by_the_same_rule() {
    let rig = with_accounts(&[]).await;
    let admin = &rig.rig.world.fixture.admin;
    // Every step of the setup done, and no template yet.
    rig.setup(true).await;
    let panel = rig.rig.get("/whatsapps/official/accounts").await;
    let page = panel.text();
    assert!(page.contains("Setting up"), "{page}");
    assert!(!page.contains("Ready"), "{page}");
    let command = report::accounts(&admin.meta_accounts().await.unwrap()).text;
    assert!(command.contains("setting up"), "{command}");
    assert!(!command.contains("ready"), "{command}");
    assert!(command.contains("An approved template"), "{command}");

    // The templates read from Meta: both say ready.
    let answer = rig
        .rig
        .post("/whatsapps/official/templates-refresh", "m=13")
        .await;
    assert_eq!(answer.status, 200, "{}", answer.text());
    let panel = rig.rig.get("/whatsapps/official/accounts").await.text();
    assert!(panel.contains("Ready"), "{panel}");
    let command = report::accounts(&admin.meta_accounts().await.unwrap()).text;
    assert!(command.contains("ready"), "{command}");
    assert!(!command.contains("setting up"), "{command}");
}

/// Meta refusing the keys of an account raises the alert of that account, once while it is
/// unseen, and the panel names the account in it.
#[tokio::test]
async fn meta_refusing_the_keys_of_an_account_raises_its_alert_in_the_panel() {
    let rig = with_accounts(&[]).await;
    rig.setup(true).await;
    let admin = &rig.rig.world.fixture.admin;
    let now = rig.rig.world.now();
    let count = || async {
        sqlx::query_scalar::<_, i64>(
            "SELECT count(*) FROM alert WHERE kind = 'official_keys_refused' \
             AND details->>'account' = 'main' AND seen_at IS NULL",
        )
        .fetch_one(&rig.rig.world.fixture.pool)
        .await
        .unwrap()
    };
    assert_eq!(count().await, 0);
    // Meta stops accepting the key: the check of the setup finds it, and the alert is raised.
    rig.meta.with(|state| state.keys.clear());
    admin
        .meta_check(&rig.rig.world.vault, &*rig.meta, None, now)
        .await
        .unwrap();
    assert_eq!(count().await, 1);
    // Again: the same alert is not repeated while it is unseen.
    admin
        .meta_check(&rig.rig.world.vault, &*rig.meta, None, now + 1)
        .await
        .unwrap();
    assert_eq!(count().await, 1);
    let page = rig.rig.get("/whatsapps").await.text();
    assert!(
        page.contains("Meta refused the keys of the account main (mission 4)."),
        "{page}"
    );
}

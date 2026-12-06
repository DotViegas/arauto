//! The official accounts in the panel (decision 0061): the window that lists them, the Actions
//! window of one and the window that asks before it is removed. Each is a window over the list
//! of the numbers; the account they name is looked up in the organization of the session, so an
//! account of another organization is "not found", never shown.
//!
//! | Address | What it does |
//! |---|---|
//! | `GET /whatsapps/official/accounts` | the window of the accounts |
//! | `GET /whatsapps/official/accounts/actions?a=NAME` | the Actions window of one account |
//! | `GET /whatsapps/official/accounts/remove?a=NAME` | the window that asks before removing it |
//! | `POST /whatsapps/official/accounts/remove` | `admin whatsapp official account remove`: the name typed |

use std::sync::Arc;

use axum::body::Body;
use axum::http::request::Parts;
use axum::http::{Method, Response, StatusCode};
use hyper::body::Incoming;

use super::html::{Arg, Html};
use super::text::{Lang, k};
use super::view::{self, AccountStanding, OfficialLine, Over};
use super::{data, http};
use crate::admin::{self, AdminError};
use crate::channel::Hub;
use crate::db::ResolvedOrg;
use crate::repo::RepoError;
use crate::repo::panel::PanelSession;

const CLOSE: &str =
    "<svg viewBox=\"0 0 14 14\" aria-hidden=\"true\"><path d=\"M2 2l10 10M12 2L2 12\"/></svg>";
const KEYS_ICON: &str = "<circle cx=\"8\" cy=\"8\" r=\"5.5\"/>";
const GUIDE_ICON: &str = "<path d=\"M3 8.5l3.2 3L13 4.5\"/>";
const BIN_ICON: &str =
    "<path d=\"M2.5 4.5h11\"/><path d=\"M6 4.5V3h4v1.5\"/><path d=\"M4 4.5l.7 8.5h6.6l.7-8.5\"/>";

/// The windows this module draws over the list, from the lowest.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Over3<'a> {
    /// The accounts.
    Accounts,
    /// The Actions of one account; `true` after a removal the hub refused.
    Actions(&'a str, bool),
    /// The question before the removal of one account; `true` when the name typed was wrong.
    Remove(&'a str, bool),
}

/// The sentence of an account's state, as the window of the accounts and its Actions say it.
fn standing_word(standing: AccountStanding) -> (view::Tone, &'static str) {
    match standing {
        AccountStanding::Ready => (view::Tone::Ok, k("Ready")),
        AccountStanding::SettingUp => (view::Tone::Wait, k("Setting up")),
        AccountStanding::KeysRefused => (view::Tone::Bad, k("Keys refused")),
    }
}

/// The line "Removed the account NAME." of the list after a removal, when `name` is the name of
/// an account that is not there any more. A read that writes nothing.
pub(super) async fn removed_said(
    hub: &Hub,
    organization: ResolvedOrg,
    query: Option<&str>,
) -> Result<Option<view::StatusLine>, RepoError> {
    let Some(name) = http::query_field(query, "removed") else {
        return Ok(None);
    };
    let Ok(parsed) = crate::meta::ids::AccountName::parse(name.trim()) else {
        return Ok(None);
    };
    if crate::repo::meta::by_name(hub.pool(), organization, &parsed)
        .await?
        .is_some()
    {
        return Ok(None);
    }
    Ok(Some(view::StatusLine {
        kind: view::StatusKind::Done(view::Tone::Ok),
        sentence: k("Removed the account {name}."),
        texts: vec![("name", parsed.as_str().to_owned())],
        codes: Vec::new(),
    }))
}

/// Answers a request for an address under `/whatsapps/official/accounts`.
pub(super) async fn answer(
    hub: &Arc<Hub>,
    organization: ResolvedOrg,
    session: PanelSession,
    lang: Lang,
    parts: &Parts,
    body: Incoming,
) -> Result<Response<Body>, RepoError> {
    let path = parts.uri.path();
    let admin = admin::Session::of_panel(
        hub.pool().clone(),
        hub.mark().clone(),
        organization,
        session.admin,
    );
    let query = parts.uri.query();
    if parts.method == Method::GET {
        let accounts = accounts_of(hub, organization).await?;
        if accounts.is_empty() {
            return Ok(http::see_other("/whatsapps/official"));
        }
        let named = match http::query_field(query, "a") {
            Some(name) => match admin.meta_account_named(&name).await {
                Ok(engine) => Some(engine.account_name),
                Err(AdminError::InvalidAccountName | AdminError::NoSuchAccount) => {
                    return Ok(http::plain(StatusCode::NOT_FOUND, "not found\n"));
                }
                Err(error) => return Ok(failed(&error)),
            },
            None => None,
        };
        let over = match (path, named.as_deref()) {
            ("/whatsapps/official/accounts", _) => Over3::Accounts,
            ("/whatsapps/official/accounts/actions", Some(name)) => Over3::Actions(name, false),
            ("/whatsapps/official/accounts/remove", Some(name)) => {
                // An account with numbers is never asked about: its Actions say why not.
                let numbers = accounts
                    .iter()
                    .find(|account| account.account == name)
                    .map_or(0, |account| account.numbers);
                if numbers > 0 {
                    Over3::Actions(name, false)
                } else {
                    Over3::Remove(name, false)
                }
            }
            _ => return Ok(http::plain(StatusCode::NOT_FOUND, "not found\n")),
        };
        return render(hub, organization, session, lang, StatusCode::OK, over).await;
    }
    if path != "/whatsapps/official/accounts/remove" {
        return Ok(http::plain(StatusCode::NOT_FOUND, "not found\n"));
    }
    let form = match http::form(&parts.headers, body).await {
        Ok(form) => form,
        Err(error) => return Ok(http::plain(error.status(), "The form was not read.\n")),
    };
    let Some(name) = form.field("a") else {
        return Ok(http::plain(StatusCode::NOT_FOUND, "not found\n"));
    };
    let engine = match admin.meta_account_named(&name).await {
        Ok(engine) => engine,
        Err(AdminError::InvalidAccountName | AdminError::NoSuchAccount) => {
            return Ok(http::plain(StatusCode::NOT_FOUND, "not found\n"));
        }
        Err(error) => return Ok(failed(&error)),
    };
    let account = engine.account_name;
    // The name typed must be the name, here on the server too.
    let typed = form.field("typed").unwrap_or_default();
    if typed.trim() != account {
        return render(
            hub,
            organization,
            session,
            lang,
            StatusCode::UNPROCESSABLE_ENTITY,
            Over3::Remove(&account, true),
        )
        .await;
    }
    match admin.official_account_remove(&account, hub.now_ms()).await {
        Ok(()) => Ok(http::see_other_to(&format!("/whatsapps?removed={account}"))),
        Err(AdminError::AccountHasNumbers(_)) => {
            render(
                hub,
                organization,
                session,
                lang,
                StatusCode::UNPROCESSABLE_ENTITY,
                Over3::Actions(&account, true),
            )
            .await
        }
        Err(error) => Ok(failed(&error)),
    }
}

fn failed(error: &AdminError) -> Response<Body> {
    tracing::error!(%error, "the window of the official accounts could not answer");
    http::plain(
        StatusCode::INTERNAL_SERVER_ERROR,
        "The hub could not answer. See its log.\n",
    )
}

async fn accounts_of(hub: &Hub, organization: ResolvedOrg) -> Result<Vec<OfficialLine>, RepoError> {
    super::official::accounts_of(hub, organization).await
}

/// The list with the windows over it, from the lowest to the one asked for.
async fn render(
    hub: &Hub,
    organization: ResolvedOrg,
    session: PanelSession,
    lang: Lang,
    status: StatusCode,
    over: Over3<'_>,
) -> Result<Response<Body>, RepoError> {
    let frame = data::frame(hub, organization, lang).await?;
    let list = data::numbers(hub, organization, lang, session.id).await?;
    let accounts = list.official.clone();
    let mut html = Html::new(lang);
    view::numbers_into(&mut html, &frame, &list, Over::Guide { refresh: None });
    let covered = !matches!(over, Over3::Accounts);
    accounts_window(&mut html, &accounts, covered);
    match over {
        Over3::Accounts => {}
        Over3::Actions(name, refused) => {
            if let Some(account) = accounts.iter().find(|account| account.account == name) {
                actions_window(&mut html, account, refused, false);
            }
        }
        Over3::Remove(name, wrong) => {
            if let Some(account) = accounts.iter().find(|account| account.account == name) {
                actions_window(&mut html, account, false, true);
                remove_window(&mut html, &account.account, wrong);
            }
        }
    }
    html.raw(view::TAIL);
    Ok(http::page(status, html.finish()))
}

/// The number of numbers of an account, in words.
fn numbers_word(html: &mut Html, n: usize) {
    if n == 1 {
        html.t(k("1 number"));
    } else {
        html.fill(k("{n} numbers"), &[("n", Arg::Number(n))]);
    }
}

/// "Official accounts": every account, its state, its numbers and what to do next.
fn accounts_window(html: &mut Html, accounts: &[OfficialLine], covered: bool) {
    html.raw(if covered {
        "<dialog open inert class=\"modal wide\" id=\"guide\" aria-labelledby=\"guide-title\">"
    } else {
        "<dialog open class=\"modal wide\" id=\"guide\" aria-labelledby=\"guide-title\">"
    })
    .raw("<div class=\"modal-head\"><h2 id=\"guide-title\" tabindex=\"-1\">")
    .t(k("Official accounts"))
    .raw("</h2><a class=\"close\" href=\"/whatsapps\" aria-label=\"")
    .t(k("Close"))
    .raw("\">")
    .raw(CLOSE)
    .raw("</a></div><div class=\"modal-body short\"><div class=\"frame\"><table class=\"list\"><thead><tr><th scope=\"col\">")
    .t(k("Account"))
    .raw("</th><th scope=\"col\">")
    .t(k("State"))
    .raw("</th><th scope=\"col\">")
    .t(k("Numbers"))
    .raw("</th><th scope=\"col\"><span class=\"sr-only\">")
    .t(k("Actions"))
    .raw("</span></th></tr></thead><tbody>");
    for account in accounts {
        let (tone, word) = standing_word(account.standing);
        html.raw("<tr><td><span class=\"name\">")
            .text(&account.account)
            .raw("</span></td><td class=\"has-sub\">");
        view::state(html, tone, word);
        if account.standing != AccountStanding::Ready {
            html.raw("<span class=\"sub\">")
                .fill(
                    k("Mission {n} of {all}"),
                    &[
                        ("n", Arg::Number(account.mission)),
                        ("all", Arg::Number(17)),
                    ],
                )
                .raw("</span>");
        }
        html.raw("</td><td class=\"second-line n-count\"><span class=\"cell-label\">")
            .t(k("Numbers"))
            .raw(": </span>")
            .number(account.numbers)
            .raw("</td><td class=\"actions-cell act two\"><div class=\"actions\"><a class=\"button\" href=\"/whatsapps/official?m=")
            .number(if account.standing == AccountStanding::Ready {
                14
            } else {
                account.mission
            })
            .raw("&amp;a=")
            .text(&account.account)
            .raw("\">")
            .t(if account.standing == AccountStanding::Ready {
                k("Add a number")
            } else {
                k("Continue setup")
            })
            .raw("</a>");
        view::more_button(
            html,
            "/whatsapps/official/accounts/actions?a=",
            &account.account,
        );
        html.raw("</div></td></tr>");
    }
    html.raw("</tbody></table></div><p class=\"hint\">")
        .t(k("Each account has its own business portfolio, app, keys and webhook address. A number uses only the keys of its account."))
        .raw("</p></div><div class=\"modal-foot\"><a class=\"button primary\" href=\"/whatsapps/official?m=0\">")
        .t(k("Set up another Meta account"))
        .raw("</a><span class=\"spacer\"></span><a class=\"button\" href=\"/whatsapps\">")
        .t(k("Close"))
        .raw("</a></div></dialog>");
}

/// One line of the Actions of an account: an icon, what it does, a value and what it asks.
fn act(
    html: &mut Html,
    to: &str,
    (label, why): (&'static str, &'static str),
    (icon, value): (&'static str, Option<usize>),
) {
    html.raw("<li><a href=\"")
        .text(to)
        .raw("\"><svg class=\"icon\" viewBox=\"0 0 16 16\" aria-hidden=\"true\">")
        .raw(icon)
        .raw("</svg><span class=\"lbl\">")
        .t(label)
        .raw("</span><span class=\"val\">");
    if let Some(mission) = value {
        html.fill(
            k("{n} of {all}"),
            &[("n", Arg::Number(mission)), ("all", Arg::Number(17))],
        );
    }
    html.raw("</span><span class=\"chev\"></span><span class=\"why\">")
        .t(why)
        .raw("</span></a></li>");
}

/// The Actions window of one account: keys, the setup guide, and removal, blocked while it has
/// numbers.
fn actions_window(html: &mut Html, account: &OfficialLine, refused: bool, covered: bool) {
    let name = account.account.as_str();
    html.raw(if covered {
        "<dialog open inert class=\"modal over-2\" aria-labelledby=\"aa-title\">"
    } else {
        "<dialog open class=\"modal over-2\" aria-labelledby=\"aa-title\">"
    })
    .raw("<div class=\"modal-head\"><h2 id=\"aa-title\" tabindex=\"-1\">")
    .text(name)
    .raw("</h2><a class=\"close\" href=\"/whatsapps/official/accounts\" aria-label=\"")
    .t(k("Close"))
    .raw("\">")
    .raw(CLOSE)
    .raw("</a></div><div class=\"modal-body short\"><div class=\"whohead\">");
    let (tone, word) = standing_word(account.standing);
    view::state(html, tone, word);
    html.raw("<span>")
        .t(k("Official account · Meta"))
        .raw("</span><span>");
    numbers_word(html, account.numbers);
    html.raw("</span></div><ul class=\"acts\">");
    act(
        html,
        &format!("/whatsapps/official?m=4&replace=1&a={name}"),
        (
            k("Replace keys"),
            k("Opens mission 4 of this account with an empty field."),
        ),
        (KEYS_ICON, None),
    );
    act(
        html,
        &format!("/whatsapps/official?a={name}"),
        (
            k("Setup guide"),
            k("The missions of this account and what Meta says now."),
        ),
        (
            GUIDE_ICON,
            Some(if account.standing == AccountStanding::Ready {
                17
            } else {
                account.mission
            }),
        ),
    );
    html.raw("</ul><ul class=\"acts end\">");
    if account.numbers > 0 {
        html.raw("<li><button type=\"button\" aria-disabled=\"true\" aria-describedby=\"rm-why\"><svg class=\"icon\" viewBox=\"0 0 16 16\" aria-hidden=\"true\">")
            .raw(BIN_ICON)
            .raw("</svg><span class=\"lbl\">")
            .t(k("Remove account"))
            .raw("</span><span class=\"val\"></span><span class=\"chev\"></span><span class=\"why stop\" id=\"rm-why\">");
        if account.numbers == 1 {
            html.fill(
                k("Remove its numbers first: {name} has 1 number."),
                &[("name", Arg::Text(name))],
            );
        } else {
            html.fill(
                k("Remove its numbers first: {name} has {n} numbers."),
                &[
                    ("name", Arg::Text(name)),
                    ("n", Arg::Number(account.numbers)),
                ],
            );
        }
        html.raw("</span></button></li>");
    } else {
        html.raw("<li><a href=\"/whatsapps/official/accounts/remove?a=")
            .text(name)
            .raw("\"><svg class=\"icon\" viewBox=\"0 0 16 16\" aria-hidden=\"true\">")
            .raw(BIN_ICON)
            .raw("</svg><span class=\"lbl\">")
            .t(k("Remove account"))
            .raw("</span><span class=\"val\"></span><span class=\"chev\"></span><span class=\"why\">")
            .t(k("Asks you to type the account name."))
            .raw("</span></a></li>");
    }
    html.raw("</ul>");
    if refused {
        html.raw("<p class=\"m-result bad\" role=\"status\"><span>")
            .t(k("A number that was removed still names this account, so it cannot be removed. Nothing was changed."))
            .raw("</span></p>");
    }
    html.raw("</div><div class=\"modal-foot\"><a class=\"button\" href=\"/whatsapps/official/accounts\">")
        .t(k("Close"))
        .raw("</a></div></dialog>");
}

/// The window that asks before an account is removed: its name, typed.
fn remove_window(html: &mut Html, name: &str, wrong: bool) {
    html.raw("<dialog open class=\"modal over-3\" role=\"alertdialog\" aria-modal=\"true\" aria-labelledby=\"rc-title\" aria-describedby=\"rc-text\"><form method=\"post\" action=\"/whatsapps/official/accounts/remove\" autocomplete=\"off\"><input type=\"hidden\" name=\"a\" value=\"")
        .text(name)
        .raw("\"><div class=\"modal-head\"><h2 id=\"rc-title\" tabindex=\"-1\">")
        .fill(
            k("Remove the account {name}?"),
            &[("name", Arg::Text(name))],
        )
        .raw("</h2><a class=\"close\" href=\"/whatsapps/official/accounts/actions?a=")
        .text(name)
        .raw("\" aria-label=\"")
        .t(k("Go back"))
        .raw("\">")
        .raw(CLOSE)
        .raw("</a></div><div class=\"modal-body short\"><p id=\"rc-text\">")
        .t(k("Its keys and app secret are erased from Arauto. Meta keeps the portfolio, the app and the Messaging account: delete them there if you want."))
        .raw("</p><div class=\"field\"><label for=\"rc-name\">")
        .t(k("Type the account name to confirm"))
        .raw("</label><input id=\"rc-name\" name=\"typed\" autocomplete=\"off\" spellcheck=\"false\" maxlength=\"64\" required data-must-match=\"")
        .text(name)
        .raw("\"")
        .raw(if wrong { " aria-invalid=\"true\"" } else { "" })
        .raw("></div>");
    if wrong {
        html.raw("<p class=\"m-result bad\" role=\"status\"><span>")
            .t(k(
                "The name typed is not the name of this account. Nothing was changed.",
            ))
            .raw("</span></p>");
    }
    html.raw("</div><div class=\"modal-foot\"><a class=\"button primary\" href=\"/whatsapps/official/accounts/actions?a=")
        .text(name)
        .raw("\">")
        .t(k("Go back"))
        .raw("</a><span class=\"spacer\"></span><button class=\"button danger\" type=\"submit\" data-needs-match=\"1\">")
        .t(k("Remove account"))
        .raw("</button></div></form></dialog>");
}

//! The page where the admin approves or refuses the sign-in of an agent of another platform:
//! `GET` and `POST /oauth/approve`. The platform sends the browser here from the authorize step
//! of the agents port; the request waits in memory under a handle that is a secret of ten
//! minutes.
//!
//! | State | When |
//! |---|---|
//! | not valid | no agents port, a handle of another shape, or a request unknown or expired (404) |
//! | signed out | no session that reaches the whole panel: a link to the sign-in that comes back here |
//! | approved, refused | the request was settled: the page says so again |
//! | none | waiting, and no line of the right kind waits for a sign-in |
//! | waiting | waiting, with the lines that may be approved |
//!
//! Only the page that has a form has the origin of the platform in its `form-action`: a browser
//! checks every redirect that follows a form against that list, so the places Cursor is known to
//! send the browser on to are there too.
//!
//! Nothing here decides what a line is: [`crate::repo::oauth::approve`] locks the line and
//! checks its kind and its open sign-in. Like [`super::view`], this module only writes: every
//! value goes through [`Html::text`].

use arauto_protocol::instruction::AgentKind;
use arauto_protocol::message::DeclaredText;
use arauto_protocol::names::HermesName;
use axum::body::Body;
use axum::http::request::Parts;
use axum::http::{Method, Response, StatusCode};
use hyper::body::Incoming;

use super::html::{Arg, Html};
use super::text::{Lang, k, tr};
use super::view;
use super::{PanelState, http, lang_of, session_of};
use crate::agents::clients;
use crate::agents::{Platform, RequestOutcome, RequestView};
use crate::audit::{self, Action, Details, Event};
use crate::channel::Hub;
use crate::db::ResolvedOrg;
use crate::repo::network::AgentLine;
use crate::repo::oauth::{Approved, NewGrant};
use crate::repo::panel::PANEL_ACTOR;
use crate::repo::{self, Admin, RepoError};

/// The logo, written by the project: no value of anyone goes inside it.
const LOGO: &str = include_str!("assets/logo.svg");

/// A time and nothing else: the page writes it in UTC and the script of the panel shows it in
/// the zone of the browser. Not a sentence: it has no translation.
const TIME_ONLY: &str = "{at}";

/// The kinds a platform that is not known may sign in.
const OAUTH_KINDS: [AgentKind; 3] = [AgentKind::Dot, AgentKind::Grok, AgentKind::Duet];

/// The length of a handle: 32 bytes in base64url without padding.
const HANDLE_LEN: usize = 43;

const GONE: &str =
    k("This sign-in request is no longer valid. Start the sign-in again on the platform.");
const NOT_WAITING: &str = k("That agent is no longer waiting for a sign-in.");

/// Whether `text` is the shape of a handle: 43 characters of the URL alphabet.
fn handle_ok(text: &str) -> bool {
    text.len() == HANDLE_LEN
        && text
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
}

/// A value as a query carries it: everything but the unreserved characters is escaped.
fn query_value(text: &str) -> String {
    text.bytes()
        .map(|byte| {
            if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
                char::from(byte).to_string()
            } else {
                format!("%{byte:02X}")
            }
        })
        .collect()
}

/// The address of the platform the browser goes back to, with `pairs` in its query. The query
/// is appended with `&` when the address has one already. Values are escaped.
fn back_to(redirect_uri: &str, pairs: &[(&str, &str)]) -> String {
    let mut address = redirect_uri.to_owned();
    for (index, (name, value)) in pairs.iter().enumerate() {
        address.push(if index == 0 && !redirect_uri.contains('?') {
            '?'
        } else {
            '&'
        });
        address.push_str(name);
        address.push('=');
        address.push_str(&query_value(value));
    }
    address
}

/// The text with its first letter in capitals, for a name that starts a sentence.
fn capitalized(text: &str) -> String {
    let mut letters = text.chars();
    match letters.next() {
        Some(first) => first.to_uppercase().chain(letters).collect(),
        None => String::new(),
    }
}

/// The platform as a sentence calls it: its name, or "the platform".
fn platform_text(lang: Lang, platform: Platform) -> String {
    platform
        .shown()
        .map_or_else(|| tr(lang, k("the platform")).to_owned(), str::to_owned)
}

/// An answer: a page, with the origin of the platform, and where it is known to lead next, in the
/// `form-action` of its policy only when the page has a form that leads there.
fn respond(status: StatusCode, html: String, form_to: Option<&RequestView>) -> Response<Body> {
    match form_to {
        Some(request) => http::page_with_form_action(
            status,
            html,
            &request.redirect_origin,
            clients::next_stops(&request.redirect_uri),
        ),
        None => http::page(status, html),
    }
}

/// The page around a state: the logo, the title, a card and the language.
fn shell(lang: Lang, card: impl FnOnce(&mut Html)) -> String {
    let mut html = Html::new(lang);
    html.raw("<!doctype html><html lang=\"")
        .raw(lang.tag())
        .raw("\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"><title>Arauto[IA] · ")
        .t(k("Panel"))
        .raw("</title><link rel=\"stylesheet\" href=\"/assets/panel.css\"><script src=\"/assets/panel.js\"></script></head><body><main class=\"entry\">")
        .raw(LOGO)
        .raw("<h1>")
        .t(k("Approve a sign-in"))
        .raw("</h1><div class=\"card\">");
    card(&mut html);
    html.raw(
        "</div><form class=\"language\" method=\"post\" action=\"/language\"><label for=\"lang\">",
    )
    .t(k("Language"))
    .raw("</label><select id=\"lang\" name=\"lang\">");
    for one in Lang::ALL {
        html.raw("<option value=\"")
            .raw(one.tag())
            .raw(if one == lang { "\" selected>" } else { "\">" })
            .raw(one.name())
            .raw("</option>");
    }
    html.raw("</select><button class=\"button\" type=\"submit\">")
        .t(k("Change"))
        .raw("</button></form></main>")
        .raw(view::TAIL);
    html.finish()
}

/// What the platform asks: who, where the browser goes back to, and when.
fn facts(html: &mut Html, request: &RequestView) {
    html.raw("<dl class=\"facts\"><dt>")
        .t(k("Asked by"))
        .raw("</dt><dd>");
    match request.platform.shown() {
        Some(shown) => html.text(shown),
        None => html.t(k("Unknown platform")),
    };
    html.raw("</dd><dt>").t(k("Returns to"));
    // OpenBot comes back to the computer where the browser runs: the page says so, in words that
    // wrap (only the address keeps the monospace that never breaks).
    if request.platform == Platform::Openbot {
        html.raw("</dt><dd><span class=\"mono\">")
            .text(&request.redirect_host)
            .raw("</span> ")
            .t(k("(this computer)"));
    } else {
        html.raw("</dt><dd class=\"mono\">")
            .text(&request.redirect_host);
    }
    html.raw("</dd><dt>")
        .t(k("Asked at"))
        .raw("</dt><dd>")
        .fill(TIME_ONLY, &[("at", Arg::Time(request.asked_at))])
        .raw("</dd></dl>");
}

/// The page of a request that is not valid, or is not here any more.
fn gone(lang: Lang) -> Response<Body> {
    http::page(
        StatusCode::NOT_FOUND,
        shell(lang, |html| {
            html.raw("<p class=\"error\" role=\"alert\">")
                .t(GONE)
                .raw("</p>");
        }),
    )
}

/// The address the sign-in leads back to this page by: the handle is of the URL alphabet, so
/// the only characters to escape are the two of the path.
fn sign_in_link(handle: &str) -> String {
    format!("/sign-in?next=%2Foauth%2Fapprove%3Frequest%3D{handle}")
}

fn signed_out(lang: Lang, request: &RequestView, handle: &str) -> Response<Body> {
    http::page(
        StatusCode::OK,
        shell(lang, |html| {
            html.raw("<h2>")
                .t(k("Sign in to the panel first"))
                .raw("</h2>");
            facts(html, request);
            html.raw("<p>")
                .t(k(
                    "Only an admin with a passkey approves a sign-in. Sign in, and this page comes back.",
                ))
                .raw("</p><div class=\"actions\"><a class=\"button primary\" href=\"")
                .text(&sign_in_link(handle))
                .raw("\">")
                .t(k("Sign in with a passkey"))
                .raw("</a></div>");
        }),
    )
}

/// The page of a request that was settled.
fn settled(lang: Lang, request: &RequestView) -> Response<Body> {
    let platform = capitalized(&platform_text(lang, request.platform));
    http::page(
        StatusCode::OK,
        shell(lang, |html| match &request.outcome {
            RequestOutcome::Approved { name } => {
                html.raw("<p class=\"status\" role=\"status\">").fill(
                    k("Approved: {name} is signed in. {platform} continues on its own; you can close this page."),
                    &[
                        ("name", Arg::Text(name.as_str())),
                        ("platform", Arg::Text(&platform)),
                    ],
                );
                html.raw("</p>");
            }
            _ => {
                html.raw("<p class=\"status idle\" role=\"status\">").fill(
                    k("Refused. Nothing was approved; {platform} receives a refusal. You can close this page."),
                    &[("platform", Arg::Text(&platform))],
                );
                html.raw("</p>");
            }
        }),
    )
}

/// The lines whose sign-in somebody opened and that this platform may sign in: those of its
/// kind, or of any of the three kinds when the platform is not known.
struct Candidates {
    /// The ones that still wait: only these can be chosen.
    open: Vec<AgentLine>,
    /// The names of the ones whose time ended with nobody signed in.
    closed: Vec<String>,
}

fn candidates(lines: Vec<AgentLine>, platform: Platform, now: i64) -> Candidates {
    let (open, closed): (Vec<AgentLine>, Vec<AgentLine>) = lines
        .into_iter()
        .filter(|line| {
            line.signin_open_at.is_some()
                && platform
                    .kind()
                    .map_or_else(|| OAUTH_KINDS.contains(&line.kind), |own| own == line.kind)
        })
        .partition(|line| repo::oauth::signin_is_open(line.signin_open_at, now));
    // A line that is signed in has nothing to open again.
    let closed = closed
        .into_iter()
        .filter(|line| line.grant.is_none())
        .map(|line| line.name.as_str().to_owned())
        .collect();
    Candidates { open, closed }
}

/// The name of the kinds a platform signs in: one, or the three joined by a slash.
fn kinds_text(platform: Platform) -> String {
    match platform.kind() {
        Some(kind) => view::kind_label(kind).to_owned(),
        None => OAUTH_KINDS
            .iter()
            .map(|kind| view::kind_label(*kind))
            .collect::<Vec<_>>()
            .join(" / "),
    }
}

/// The two ways out of the page: the hidden handle starts every form of it.
fn form_start(html: &mut Html, handle: &str) {
    html.raw("<form method=\"post\" action=\"/oauth/approve\"><input type=\"hidden\" name=\"request\" value=\"")
        .text(handle)
        .raw("\">");
}

/// What to do about the lines whose sign-in closed because its time ended.
fn closed_note(html: &mut Html, names: &[String], platform: &str) {
    html.raw("<p class=\"error\" role=\"alert\">")
        .fill(
            k("The sign-in of {name} closed: it stays open for 30 minutes. In the AI agents tab, on its line, \"Actions\", then \"Sign in again\". Then start the sign-in on {platform} again. For another agent, create its line first."),
            &[
                ("name", Arg::Text(&names.join(", "))),
                ("platform", Arg::Text(platform)),
            ],
        )
        .raw("</p>");
}

/// The page of a request that waits: the lines to choose from, or the state with none.
fn waiting(
    lang: Lang,
    request: &RequestView,
    handle: &str,
    candidates: &Candidates,
    said: Option<&'static str>,
) -> Response<Body> {
    let lines = &candidates.open;
    let platform = platform_text(lang, request.platform);
    let html = shell(lang, |html| {
        if lines.is_empty() {
            html.raw("<h2>")
                .t(k("No agent is waiting for a sign-in"))
                .raw("</h2>");
            facts(html, request);
            if let Some(said) = said {
                html.raw("<p class=\"error\" role=\"alert\">")
                    .t(said)
                    .raw("</p>");
            }
            if candidates.closed.is_empty() {
                html.raw("<p class=\"error\" role=\"alert\">").fill(
                    k("Create the line first: in the AI agents tab, \"Connect an agent\", then {kind}. Then start the sign-in on {platform} again."),
                    &[
                        ("kind", Arg::Text(&kinds_text(request.platform))),
                        ("platform", Arg::Text(&platform)),
                    ],
                );
                html.raw("</p>");
            } else {
                closed_note(html, &candidates.closed, &platform);
            }
            form_start(html, handle);
            html.raw("<div class=\"actions\"><a class=\"button\" href=\"/\">")
                .t(k("Open the panel"))
                .raw("</a><button class=\"button\" type=\"submit\" name=\"choice\" value=\"refuse\">")
                .t(k("Refuse"))
                .raw("</button></div></form>");
            return;
        }
        html.raw("<h2>")
            .fill(
                k("{platform} asks to sign in as an agent"),
                &[("platform", Arg::Text(&capitalized(&platform)))],
            )
            .raw("</h2>");
        facts(html, request);
        if let Some(said) = said {
            html.raw("<p class=\"error\" role=\"alert\">")
                .t(said)
                .raw("</p>");
        }
        form_start(html, handle);
        html.raw("<fieldset><legend>")
            .t(k("Which agent is it?"))
            .raw("</legend>");
        for line in lines {
            html.raw("<label class=\"kind-opt\"><input type=\"radio\" name=\"hermes\" value=\"")
                .text(line.name.as_str())
                .raw("\" required");
            // With one line the choice is made; with several, the admin makes it. A line that
            // closed counts: the one that is left may not be the one the admin wants.
            if lines.len() == 1 && candidates.closed.is_empty() {
                html.raw(" checked");
            }
            html.raw(">");
            view::agent_icon(html, line.kind);
            html.raw("<span><span class=\"kname\"><b>")
                .text(line.name.as_str())
                .raw("</b></span><span class=\"opt-hint\">")
                .fill(
                    k("{kind} · waiting for sign-in since {time}"),
                    &[
                        ("kind", Arg::Text(view::kind_label(line.kind))),
                        ("time", Arg::Time(line.signin_open_at.unwrap_or_default())),
                    ],
                )
                .raw("</span></span></label>");
        }
        html.raw("</fieldset>");
        if !candidates.closed.is_empty() {
            closed_note(html, &candidates.closed, &platform);
        }
        if request.platform == Platform::Openbot {
            html.raw("<p class=\"hint\">")
                .t(k(
                    "Approve only if you just started this sign-in in OpenBot on this computer.",
                ))
                .raw("</p>");
        }
        // The address of `/agents/` is not only Grok Bot's.
        if request.redirect_uri == clients::CURSOR_AGENTS_RETURN {
            html.raw("<p class=\"hint\">")
                .t(k(
                    "Another Cursor agent, not only Grok Bot, may use this address. Approve only if you started this sign-in in Grok Bot.",
                ))
                .raw("</p>");
        }
        html.raw("<p class=\"hint\">")
            .fill(
                k("Approve only if you started this sign-in on {platform} just now. {platform} will read and send notes as {name}, within its links."),
                &[
                    ("platform", Arg::Text(&platform)),
                    ("name", Arg::Text(tr(lang, k("the chosen agent")))),
                ],
            )
            .raw("</p><div class=\"actions\"><button class=\"button primary\" type=\"submit\" name=\"choice\" value=\"approve\">")
            .t(k("Approve"))
            .raw("</button><button class=\"button\" type=\"submit\" name=\"choice\" value=\"refuse\" formnovalidate>")
            .t(k("Refuse"))
            .raw("</button></div></form>");
    });
    respond(StatusCode::OK, html, Some(request))
}

/// The page of a request, in the state it is in. `session` is the organization of a session
/// that reaches the whole panel, when the request has one.
async fn render(
    hub: &Hub,
    lang: Lang,
    request: &RequestView,
    handle: &str,
    session: Option<ResolvedOrg>,
    now: i64,
    said: Option<&'static str>,
) -> Result<Response<Body>, RepoError> {
    let Some(organization) = session else {
        return Ok(signed_out(lang, request, handle));
    };
    if request.outcome != RequestOutcome::Waiting {
        return Ok(settled(lang, request));
    }
    let lines = candidates(
        repo::network::agent_lines(hub.pool(), organization).await?,
        request.platform,
        now,
    );
    Ok(waiting(lang, request, handle, &lines, said))
}

/// `GET /oauth/approve?request=` and `POST /oauth/approve`.
pub(super) async fn answer(
    hub: &Hub,
    panel: &PanelState,
    parts: &Parts,
    body: Incoming,
) -> Result<Response<Body>, RepoError> {
    let lang = lang_of(&parts.headers);
    let Some(agents) = hub.agents() else {
        return Ok(gone(lang));
    };
    let session = session_of(hub, panel, &parts.headers).await?;
    let form = if parts.method == Method::POST {
        match http::form(&parts.headers, body).await {
            Ok(form) => Some(form),
            Err(error) => return Ok(http::plain(error.status(), "The form was not read.\n")),
        }
    } else {
        None
    };
    // After the form arrived: a slow one cannot approve a sign-in that closed meanwhile.
    let now = hub.now_ms();
    let handle = match &form {
        Some(form) => form.field("request").map(|text| text.to_string()),
        None => http::query_field(parts.uri.query(), "request").map(|text| text.to_string()),
    };
    let Some(handle) = handle.filter(|handle| handle_ok(handle)) else {
        return Ok(gone(lang));
    };
    let Some(request) = agents.request(&handle, now) else {
        return Ok(gone(lang));
    };
    let organization = session.map(|(organization, _)| organization);
    // A look at the page, or a form of someone who is not signed in, or of a request that was
    // settled already: the page only shows where things stand.
    let (Some(form), Some((organization, session))) = (form, session) else {
        return render(hub, lang, &request, &handle, organization, now, None).await;
    };
    if request.outcome != RequestOutcome::Waiting {
        return render(hub, lang, &request, &handle, Some(organization), now, None).await;
    }
    let choice = form.field("choice").map(|text| text.to_string());
    match choice.as_deref() {
        Some("refuse") => {
            if !agents.settle(&handle, RequestOutcome::Refused, now) {
                let request = agents.request(&handle, now).unwrap_or(request);
                return render(hub, lang, &request, &handle, Some(organization), now, None).await;
            }
            let admin = Admin {
                id: session.admin,
                os_user: DeclaredText::lossy(PANEL_ACTOR),
            };
            audit::record(
                hub.pool(),
                now,
                &Event::new(Action::OauthRefused, admin.actor())
                    .in_organization(organization)
                    .with(Details::new().word("platform", request.platform.word())),
            )
            .await?;
            let mut pairs = vec![("error", "access_denied")];
            if let Some(state) = request.state.as_deref() {
                pairs.push(("state", state));
            }
            let issuer = agents.public().origin();
            pairs.push(("iss", &issuer));
            Ok(http::see_other_to(&back_to(&request.redirect_uri, &pairs)))
        }
        Some("approve") => {
            let chosen = form
                .field("hermes")
                .and_then(|text| HermesName::parse(text.trim()).ok());
            let Some(chosen) = chosen else {
                return render(hub, lang, &request, &handle, Some(organization), now, None).await;
            };
            let allowed = request
                .platform
                .kind()
                .map_or_else(|| OAUTH_KINDS.to_vec(), |kind| vec![kind]);
            let admin = Admin {
                id: session.admin,
                os_user: DeclaredText::lossy(PANEL_ACTOR),
            };
            let approved = repo::oauth::approve(
                hub.pool(),
                hub.mark(),
                organization,
                &admin,
                &chosen,
                &allowed,
                NewGrant {
                    client_id: &request.client_id,
                    redirect_uri: &request.redirect_uri,
                    code_challenge: &request.code_challenge,
                    platform_word: request.platform.word(),
                },
                now,
            )
            .await?;
            match approved {
                Approved::NotWaiting => {
                    render(
                        hub,
                        lang,
                        &request,
                        &handle,
                        Some(organization),
                        now,
                        Some(NOT_WAITING),
                    )
                    .await
                }
                Approved::Done { code, .. } => {
                    // Two forms at the same moment: the first to settle is the one the platform
                    // hears. The code of the other is never shown and dies in a minute.
                    if !agents.settle(&handle, RequestOutcome::Approved { name: chosen }, now) {
                        let request = agents.request(&handle, now).unwrap_or(request);
                        return render(hub, lang, &request, &handle, Some(organization), now, None)
                            .await;
                    }
                    let mut pairs = vec![("code", code.expose())];
                    if let Some(state) = request.state.as_deref() {
                        pairs.push(("state", state));
                    }
                    let issuer = agents.public().origin();
                    pairs.push(("iss", &issuer));
                    Ok(http::see_other_to(&back_to(&request.redirect_uri, &pairs)))
                }
            }
        }
        _ => render(hub, lang, &request, &handle, Some(organization), now, None).await,
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;

    #[test]
    fn a_handle_is_43_characters_of_the_url_alphabet() {
        assert!(handle_ok(&"a".repeat(43)));
        assert!(handle_ok(&format!("{}-_", "Z9".repeat(20) + "x")));
        assert!(!handle_ok(&"a".repeat(42)));
        assert!(!handle_ok(&"a".repeat(44)));
        assert!(!handle_ok(&format!("{}+", "a".repeat(42))));
        assert!(!handle_ok(&format!("{}=", "a".repeat(42))));
        assert!(!handle_ok(""));
    }

    #[test]
    fn the_query_goes_after_the_address_with_the_right_separator_and_escaped() {
        assert_eq!(
            back_to("https://p.example/cb", &[("code", "a b&c"), ("iss", "x")]),
            "https://p.example/cb?code=a%20b%26c&iss=x"
        );
        assert_eq!(
            back_to(
                "https://p.example/cb?tenant=7",
                &[("error", "access_denied")]
            ),
            "https://p.example/cb?tenant=7&error=access_denied"
        );
    }

    #[test]
    fn a_name_that_starts_a_sentence_is_capitalized() {
        assert_eq!(capitalized("the platform"), "The platform");
        assert_eq!(capitalized("ChatGPT"), "ChatGPT");
        assert_eq!(capitalized(""), "");
    }
}

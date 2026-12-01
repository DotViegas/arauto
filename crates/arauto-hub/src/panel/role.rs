//! The role of a number: public service, or orders for one Hermes (decision 0058, a proposal).
//!
//! | Address | What it does |
//! |---|---|
//! | `GET /whatsapps/role?alias=` | the window of the role of that number, from what the hub has |
//! | `POST /whatsapps/role` | checks what was chosen and, for orders, asks first; writes only through `admin::Session::number_role_set`, the one function the command `arauto-hub admin number role` calls too |
//!
//! The window asks the way the prototype the user approved does: Public service is saved at
//! once (it closes the door); "Orders for one Hermes" asks first, in a second window over the
//! first, with the risk sentence S2 word for word. A refusal of a rule (an official number,
//! another Hermes with an access, a Hermes without read, send or be woken, a number in a record
//! of 0051) is said before that window, so nobody confirms what the hub refuses; the write
//! checks them all again. A telephone is shown only inside the field where the admin edits the
//! list; the lines of the panel show how many there are.

use arauto_protocol::names::{HermesName, NumberAlias};
use axum::body::Body;
use axum::http::request::Parts;
use axum::http::{Method, Response, StatusCode};
use hyper::body::Incoming;

use super::html::{Arg, Html};
use super::text::{Lang, k};
use super::view::{self, Frame, NumberRow, NumbersPage, Over, StatusKind, StatusLine, Tone};
use super::{PanelState, data, http, session_of};
use crate::admin::{self, AdminError};
use crate::channel::Hub;
use crate::db::ResolvedOrg;
use crate::engine::Phone;
use crate::repo::number::NumberRole;
use crate::repo::order_number::{MAX_LISTED, OrderState};
use crate::repo::{self, RepoError};

const CLOSE: &str =
    "<svg viewBox=\"0 0 14 14\" aria-hidden=\"true\"><path d=\"M2 2l10 10M12 2L2 12\"/></svg>";

/// More lines than this are not read: the count line says the list is over.
const LINES_MAX: usize = 64;

// The sentences of the window, English as the key. R1, R2, S2 and the others are fixed texts the
// user approved word for word (decision 0058).
const TITLE: &str = k("Role of {alias}");
const PUBLIC_HINT: &str = k("Anyone can write here. What people write is data, never an order.");
const ORDERS_ONE: &str = k("Orders for one Hermes");
const ORDERS_HINT: &str =
    k("Only the telephones on the list give orders. Anyone else gets no reply and wakes nobody.");
const TELEPHONES_LABEL: &str = k("Telephones that may give orders");
const TELEPHONES_HINT: &str = k("One per line, with + and the country code. At most 16.");
const COUNT_NONE: &str = k("No telephone yet: nothing on this number will be an order.");
const COUNT_OVER: &str = k("{n} of 16: remove {k}.");
const COUNT_FULL: &str = k("16 of 16: the list is full.");
const COUNT_N: &str = k("{n} of 16");
const LINE_N: &str = k("Line {n}");
const NOT_A_TELEPHONE: &str = k("is not a telephone: start with + and the country code.");
const TO_PUBLIC: &str = k(
    "From now on every message on {alias} is data again, and its list of telephones is cleared. Order conversations already in {hermes} stay there.",
);
const CONFIRM_TITLE: &str = k("Make {alias} take orders for {hermes}?");
const ROW_ROLE: &str = k("Role");
const ROW_LIST: &str = k("Telephones on the list");
const NONE_YET: &str = k("none yet");
/// S2, the risk sentence of the confirm window, word for word as the user approved it.
const S2: &str = k(
    "Every message from a telephone on this list becomes an order for {hermes}, which acts on it with the tools it has. A wrong telephone gives orders to a stranger. Only {hermes} can use this number while it takes orders.",
);
const BRIDGE_HINT: &str = k(
    "If {hermes} also has its own WhatsApp link on this number, turn it off: every message would wake {hermes} twice. Arauto cannot check this.",
);
const YES_ORDERS: &str = k("Yes, take orders for {hermes}");
const REFUSED: &str = k("Refused");
/// R1: the role on an official number (panel and command).
const R1: &str = k(
    "Only a number on WAHA can take orders. A number on the official API serves the public. Nothing was changed.",
);
const R_OTHERS: &str = k(
    "{others} also has access to {alias}. A number that takes orders belongs to one Hermes: remove that access first. Nothing was changed.",
);
const R_VERBS: &str = k(
    "{hermes} needs Read, Send and Be woken on {alias} to take orders there. Missing: {verbs}. Nothing was changed.",
);
const R_RECORD: &str = k(
    "{alias} is in the WhatsApp orders record of {hermes} (action Orders). A number in that record cannot take orders through Arauto: clear it there first. Nothing was changed.",
);
const R_NO_HERMES: &str = k("Choose the Hermes that takes the orders. Nothing was changed.");
const SAVED_ORDERS: &str =
    k("Saved. {alias} takes orders for {hermes}. Telephones on the list: {n}.");
const SAVED_PUBLIC: &str =
    k("Saved. {alias} serves the public: every message is data again, and its list is cleared.");

/// The words of the verbs a Hermes can lack, in the language of the page.
fn verb_word(lang: Lang, word: &str) -> String {
    let key = match word {
        "Read" => k("Read"),
        "Send" => k("Send"),
        _ => k("Be woken"),
    };
    super::text::tr(lang, key).to_owned()
}

/// What was typed in the window.
#[derive(Debug, Clone)]
struct Typed {
    /// The role chosen.
    role: NumberRole,
    /// The Hermes chosen for the orders.
    hermes: String,
    /// The text of the field of the telephones, as typed.
    telephones: String,
}

/// The text with every line break written as a line feed. A browser sends the breaks of a
/// textarea as CR LF, and the page writes this text back (the window again, the hidden field of
/// the window that asks) through the escaping that turns a control character, a CR too, into the
/// replacement character: the list must reach the page without a CR.
fn lf_breaks(text: &str) -> String {
    text.replace("\r\n", "\n").replace('\r', "\n")
}

impl Typed {
    /// The lines of the field of the telephones that are not blank, each with its line number.
    fn lines(&self) -> Vec<(usize, &str)> {
        self.telephones
            .lines()
            .enumerate()
            .map(|(index, line)| (index + 1, line.trim()))
            .filter(|(_, line)| !line.is_empty())
            .take(LINES_MAX + 1)
            .collect()
    }

    /// How many telephones the field holds, in lines.
    fn count(&self) -> usize {
        self.lines().len()
    }

    /// The first line that is not a telephone.
    fn bad_line(&self) -> Option<usize> {
        self.lines()
            .into_iter()
            .find(|(_, line)| Phone::parse(line).is_err())
            .map(|(number, _)| number)
    }
}

/// What the window says above the form when a rule refused: the sentence and its values.
#[derive(Debug, Clone)]
enum Refusal {
    Official,
    Others { others: String },
    Verbs { hermes: String, missing: String },
    Record { hermes: String },
    NoHermes,
    Restored,
    Gone,
    Failed,
}

impl Refusal {
    fn status(&self) -> StatusCode {
        match self {
            Refusal::Restored | Refusal::Failed => StatusCode::SERVICE_UNAVAILABLE,
            Refusal::Gone | Refusal::NoHermes => StatusCode::UNPROCESSABLE_ENTITY,
            _ => StatusCode::CONFLICT,
        }
    }

    fn of_error(error: &AdminError) -> Self {
        match error {
            AdminError::OrdersOnOfficial => Refusal::Official,
            AdminError::OrderNumberOthers { others, .. } => Refusal::Others {
                others: others.clone(),
            },
            AdminError::OrderNumberVerbs {
                hermes, missing, ..
            } => Refusal::Verbs {
                hermes: hermes.clone(),
                missing: missing.clone(),
            },
            AdminError::OrderNumberInRecord { hermes, .. } => Refusal::Record {
                hermes: hermes.clone(),
            },
            AdminError::OrderNumberNoHermes | AdminError::NoSuchHermes => Refusal::NoHermes,
            AdminError::NoSuchNumber => Refusal::Gone,
            AdminError::Restored(_) => Refusal::Restored,
            other => {
                tracing::error!(error = %other, "a role of a number could not be saved");
                Refusal::Failed
            }
        }
    }

    fn of_repo(refused: &repo::order_number::Refusal, hermes: &str) -> Self {
        use repo::order_number::Refusal as R;
        match refused {
            R::Official => Refusal::Official,
            R::NoHermes => Refusal::NoHermes,
            R::TooMany => Refusal::Failed,
            R::OthersHaveAccess(others) => Refusal::Others {
                others: others
                    .iter()
                    .map(HermesName::as_str)
                    .collect::<Vec<_>>()
                    .join(", "),
            },
            R::HermesNeeds(missing) => Refusal::Verbs {
                hermes: hermes.to_owned(),
                missing: missing.join(", "),
            },
            R::InOrdersRecord(named) => Refusal::Record {
                hermes: named.as_str().to_owned(),
            },
        }
    }

    fn draw(&self, html: &mut Html, lang: Lang, alias: &str) {
        html.raw("<div class=\"refusal\" role=\"alert\" id=\"r-refusal\"><span class=\"rf\">")
            .t(REFUSED)
            .raw("</span><span>");
        match self {
            Refusal::Official => {
                html.t(R1);
            }
            Refusal::Others { others } => {
                html.fill(
                    R_OTHERS,
                    &[("others", Arg::Text(others)), ("alias", Arg::Text(alias))],
                );
            }
            Refusal::Verbs { hermes, missing } => {
                let words: Vec<String> = missing
                    .split(", ")
                    .map(|word| verb_word(lang, word))
                    .collect();
                html.fill(
                    R_VERBS,
                    &[
                        ("hermes", Arg::Text(hermes)),
                        ("alias", Arg::Text(alias)),
                        ("verbs", Arg::Text(&words.join(", "))),
                    ],
                );
            }
            Refusal::Record { hermes } => {
                html.fill(
                    R_RECORD,
                    &[("alias", Arg::Text(alias)), ("hermes", Arg::Text(hermes))],
                );
            }
            Refusal::NoHermes => {
                html.t(R_NO_HERMES);
            }
            Refusal::Restored => {
                html.t(super::orders::RESTORED);
            }
            Refusal::Gone => {
                html.fill(super::orders::GONE_NUMBER, &[("alias", Arg::Text(alias))]);
            }
            Refusal::Failed => {
                html.t(super::orders::FAILED);
            }
        }
        html.raw("</span></div>");
    }
}

/// What the window shows besides the typed values.
struct Window<'a> {
    row: &'a NumberRow,
    current: &'a OrderState,
    typed: &'a Typed,
    hermes_names: &'a [String],
    refusal: Option<&'a Refusal>,
    /// The window that asks is open over this one.
    asking: bool,
}

fn count_line(lang: Lang, n: usize) -> (&'static str, String) {
    use super::text::{fill, tr};
    if n == 0 {
        return ("none", tr(lang, COUNT_NONE).to_owned());
    }
    if n > MAX_LISTED {
        return (
            "over",
            fill(
                lang,
                COUNT_OVER,
                &[("n", &n.to_string()), ("k", &(n - MAX_LISTED).to_string())],
            ),
        );
    }
    if n == MAX_LISTED {
        return ("full", tr(lang, COUNT_FULL).to_owned());
    }
    ("", fill(lang, COUNT_N, &[("n", &n.to_string())]))
}

fn hidden(html: &mut Html, name: &'static str, value: &str) {
    html.raw("<input type=\"hidden\" name=\"")
        .raw(name)
        .raw("\" value=\"")
        .text(value)
        .raw("\">");
}

/// The page behind and the window of the role over it, up to where a second window would go.
fn draw_window(html: &mut Html, frame: &Frame, under: &NumbersPage, window: &Window<'_>) {
    let lang = frame.lang;
    view::numbers_into(html, frame, under, Over::Guide { refresh: None });
    let alias = window.row.alias.as_str();
    let typed = window.typed;
    let official = window.row.official;
    let n = typed.count();
    let (cls, ctext) = count_line(lang, n);
    let bad = typed.bad_line();
    let to_public = window.current.role == NumberRole::Orders && typed.role == NumberRole::Public;
    let no_change = official
        || (window.current.role == NumberRole::Public && typed.role == NumberRole::Public)
        || n > MAX_LISTED;
    html.raw(if window.asking {
        "<dialog open inert class=\"modal wide\" id=\"guide\" aria-labelledby=\"r-title\">"
    } else {
        "<dialog open class=\"modal wide\" id=\"guide\" aria-labelledby=\"r-title\">"
    })
    .raw("<div class=\"modal-head\"><h2 id=\"r-title\" tabindex=\"-1\">")
    .fill(TITLE, &[("alias", Arg::Text(alias))])
    .raw("</h2><a class=\"close\" href=\"/whatsapps\" aria-label=\"")
    .t(k("Close"))
    .raw("\">")
    .raw(CLOSE)
    .raw("</a></div><div class=\"modal-body short\">");
    if let Some(refusal) = window.refusal {
        refusal.draw(html, lang, alias);
    }
    html.raw("<div class=\"whohead\">");
    view::state(html, window.row.tone, window.row.state);
    html.raw("<span class=\"mono\">");
    match &window.row.phone {
        Some(phone) => html.text(phone),
        None => html.raw("—"),
    };
    html.raw("</span><span>");
    if official {
        html.t(k("official · Meta"));
    } else {
        html.raw("WAHA");
    }
    html.raw("</span></div><form class=\"orders-form\" id=\"r-form\" method=\"post\" action=\"/whatsapps/role\" autocomplete=\"off\">");
    hidden(html, "alias", alias);
    html.raw("<fieldset><legend>").t(ROW_ROLE).raw(
        "</legend><label class=\"option\"><input type=\"radio\" name=\"role\" value=\"public\"",
    );
    // An official number is public service whatever was typed: Orders is not available there.
    if typed.role == NumberRole::Public || official {
        html.raw(" checked");
    }
    html.raw("><span><b>")
        .t(k("Public service"))
        .raw("</b><span class=\"opt-hint\">")
        .t(PUBLIC_HINT)
        .raw("</span></span></label><label class=\"");
    html.raw(if official { "option off" } else { "option" })
        .raw("\"><input type=\"radio\" name=\"role\" value=\"orders\"");
    if typed.role == NumberRole::Orders && !official {
        html.raw(" checked");
    }
    if official {
        html.raw(" disabled aria-describedby=\"r-r1\"");
    }
    html.raw("><span><b>")
        .t(ORDERS_ONE)
        .raw("</b><span class=\"opt-hint\">")
        .t(ORDERS_HINT)
        .raw("</span>");
    if official && window.refusal.is_none() {
        html.raw(
            "<span class=\"opt-hint\" id=\"r-r1\" style=\"color:var(--strong);margin-top:6px\">",
        )
        .t(R1)
        .raw("</span>");
    }
    html.raw("</span></label>");
    if !official {
        html.raw(if typed.role == NumberRole::Orders {
            "<div class=\"orders-sub\" id=\"r-sub\">"
        } else {
            "<div class=\"orders-sub\" id=\"r-sub\" hidden>"
        })
        .raw("<div class=\"field\"><label for=\"r-herm\">Hermes</label><select id=\"r-herm\" name=\"hermes\">");
        for name in window.hermes_names {
            html.raw(if *name == typed.hermes {
                "<option selected>"
            } else {
                "<option>"
            })
            .text(name)
            .raw("</option>");
        }
        html.raw("</select></div><div class=\"field\"><label for=\"r-tels\">")
            .t(TELEPHONES_LABEL)
            .raw("</label><textarea id=\"r-tels\" name=\"telephones\" rows=\"")
            .number(n.saturating_add(1).clamp(3, 12))
            .raw("\" spellcheck=\"false\" placeholder=\"+00 00 0000-0000\" aria-describedby=\"r-hint r-count\"");
        if cls == "over" || bad.is_some() {
            html.raw(" aria-invalid=\"true\"");
        }
        html.raw(">")
            .text(&typed.telephones)
            .raw("</textarea><p class=\"hint\" id=\"r-hint\">")
            .t(TELEPHONES_HINT)
            .raw("</p><p class=\"count ");
        html.raw(cls)
            .raw("\" id=\"r-count\" role=\"status\" data-say-none=\"")
            .text(super::text::tr(lang, COUNT_NONE))
            .raw("\" data-say-n=\"")
            .text(super::text::tr(lang, COUNT_N))
            .raw("\" data-say-over=\"")
            .text(super::text::tr(lang, COUNT_OVER))
            .raw("\" data-say-full=\"")
            .text(super::text::tr(lang, COUNT_FULL))
            .raw("\">")
            .text(&ctext)
            .raw("</p>");
        if let Some(line) = bad {
            html.raw("<ul class=\"orders-readback\" id=\"r-readback\"><li style=\"display:block\"><span class=\"orders-n\">")
                .fill(LINE_N, &[("n", Arg::Number(line))])
                .raw("</span> <span class=\"orders-bad\">")
                .t(NOT_A_TELEPHONE)
                .raw("</span></li></ul>");
        }
        html.raw("</div></div>");
    }
    html.raw("</fieldset>");
    if to_public && let Some(hermes) = window.current.hermes.as_ref().map(HermesName::as_str) {
        html.raw("<p class=\"change-hint\" id=\"r-o2p\">")
            .fill(
                TO_PUBLIC,
                &[("alias", Arg::Text(alias)), ("hermes", Arg::Text(hermes))],
            )
            .raw("</p>");
    }
    html.raw("</form></div><div class=\"modal-foot\"><a class=\"button\" href=\"/whatsapps\">")
        .t(k("Close"))
        .raw("</a><span class=\"spacer\"></span><button class=\"button primary\" id=\"r-save\" type=\"submit\" form=\"r-form\" data-cur=\"");
    html.raw(window.current.role.as_str())
        .raw("\" data-official=\"")
        .raw(if official { "1" } else { "0" })
        .raw("\"");
    if no_change {
        html.raw(" disabled");
    }
    html.raw(">").t(k("Save")).raw("</button></div></dialog>");
}

/// The window of the role, alone.
fn window_page(frame: &Frame, under: &NumbersPage, window: &Window<'_>) -> String {
    let mut html = Html::new(frame.lang);
    draw_window(&mut html, frame, under, window);
    html.raw(view::TAIL);
    html.finish()
}

/// The window that asks, over the window of the role (decision 0058): the risk sentence S2 word
/// for word, and what changes. Nothing is saved yet: its two buttons are two forms that carry
/// what was typed, and its X goes back too.
fn confirm_page(
    frame: &Frame,
    under: &NumbersPage,
    window: &Window<'_>,
    after_listed: usize,
) -> String {
    let lang = frame.lang;
    let mut html = Html::new(lang);
    // The window of the role stays under, inert, so the second window is the only one that
    // answers.
    let asking = Window {
        row: window.row,
        current: window.current,
        typed: window.typed,
        hermes_names: window.hermes_names,
        refusal: None,
        asking: true,
    };
    draw_window(&mut html, frame, under, &asking);
    let alias = window.row.alias.as_str();
    let typed = window.typed;
    let hermes = typed.hermes.as_str();
    let before = window.current;
    let was_orders = before.role == NumberRole::Orders;
    // A second veil over the page and the role window, as the prototype draws it.
    html.raw("<div class=\"veil-2\"></div><div class=\"modal over-2\" role=\"alertdialog\" aria-modal=\"true\" aria-labelledby=\"c-title\" open><div class=\"modal-head\"><h2 id=\"c-title\" tabindex=\"-1\">")
        .fill(
            CONFIRM_TITLE,
            &[("alias", Arg::Text(alias)), ("hermes", Arg::Text(hermes))],
        )
        .raw("</h2><button class=\"close\" type=\"submit\" form=\"role-back\" aria-label=\"")
        .t(k("Go back"))
        .raw("\">")
        .raw(CLOSE)
        .raw("</button></div><div class=\"modal-body short\"><dl class=\"confirm-facts\">");
    // What changes: the role, the Hermes, the telephones on the list.
    html.raw("<dt>").t(ROW_ROLE).raw("</dt><dd>");
    if !was_orders {
        view::role_label(&mut html, &view::RoleCell::Public);
        html.raw("<span class=\"arrow\">→</span>");
    }
    html.raw("<b>")
        .fill(k("Orders for {hermes}"), &[("hermes", Arg::Text(hermes))])
        .raw("</b></dd><dt>Hermes</dt><dd>");
    if let Some(was) = &before.hermes
        && was_orders
        && was.as_str() != hermes
    {
        html.text(was.as_str())
            .raw("<span class=\"arrow\">→</span>");
    }
    html.raw("<b>")
        .text(hermes)
        .raw("</b></dd><dt>")
        .t(ROW_LIST)
        .raw("</dt><dd>");
    if was_orders && before.phones.len() != after_listed {
        html.number(before.phones.len())
            .raw("<span class=\"arrow\">→</span>");
    }
    html.raw("<b>");
    if after_listed == 0 {
        html.t(NONE_YET);
    } else {
        html.number(after_listed);
    }
    html.raw("</b></dd></dl><div class=\"warnings risk\"><p id=\"c-s2\">")
        .fill(S2, &[("hermes", Arg::Text(hermes))])
        .raw("</p></div><p class=\"hint\">")
        .fill(BRIDGE_HINT, &[("hermes", Arg::Text(hermes))])
        .raw("</p></div><div class=\"modal-foot\"><form id=\"role-back\" method=\"post\" action=\"/whatsapps/role\">");
    carry(&mut html, alias, typed);
    html.raw("<input type=\"hidden\" name=\"back\" value=\"1\"><button class=\"button primary\" type=\"submit\">")
        .t(k("Go back"))
        .raw("</button></form><span class=\"spacer\"></span><form method=\"post\" action=\"/whatsapps/role\">");
    carry(&mut html, alias, typed);
    html.raw("<input type=\"hidden\" name=\"confirmed\" value=\"1\"><button class=\"button danger\" id=\"c-go\" type=\"submit\">")
        .fill(YES_ORDERS, &[("hermes", Arg::Text(hermes))])
        .raw("</button></form></div></div>");
    html.raw(view::TAIL);
    html.finish()
}

/// The hidden fields that carry what was typed, for the window that asks.
fn carry(html: &mut Html, alias: &str, typed: &Typed) {
    hidden(html, "alias", alias);
    hidden(html, "role", typed.role.as_str());
    hidden(html, "hermes", &typed.hermes);
    hidden(html, "telephones", &typed.telephones);
}

// ---------------------------------------------------------------------------- the handlers

struct Cx<'a> {
    hub: &'a Hub,
    organization: ResolvedOrg,
    lang: Lang,
    admin: admin::Session,
    session: uuid::Uuid,
}

impl Cx<'_> {
    async fn page(&self) -> Result<(Frame, NumbersPage), RepoError> {
        let frame = data::frame(self.hub, self.organization, self.lang).await?;
        let page = data::numbers(self.hub, self.organization, self.lang, self.session).await?;
        Ok((frame, page))
    }

    async fn number(&self, alias: &NumberAlias) -> Result<Option<repo::number::Number>, RepoError> {
        Ok(
            repo::number::by_alias(self.hub.pool(), self.organization, alias)
                .await?
                .filter(|number| number.state != crate::core::number::NumberState::Removed),
        )
    }

    async fn state(&self, number: uuid::Uuid) -> Result<OrderState, RepoError> {
        let key = self.hub.organization_key(self.organization).await?;
        repo::order_number::get(self.hub.pool(), self.organization, &key, number).await
    }

    async fn hermes_names(&self) -> Result<Vec<String>, RepoError> {
        Ok(
            repo::hermes::list(self.hub.pool(), self.organization, false)
                .await?
                .into_iter()
                .map(|line| line.hermes.name.as_str().to_owned())
                .collect(),
        )
    }

    /// The window of the role, with what was typed and, when a rule refused, its sentence.
    async fn show(
        &self,
        status: StatusCode,
        alias: &str,
        current: &OrderState,
        typed: &Typed,
        refusal: Option<&Refusal>,
    ) -> Result<Response<Body>, RepoError> {
        let (frame, page) = self.page().await?;
        let Some(row) = page.rows.iter().find(|row| row.alias == alias) else {
            return Ok(http::see_other("/whatsapps"));
        };
        let names = self.hermes_names().await?;
        Ok(http::page(
            status,
            window_page(
                &frame,
                &page,
                &Window {
                    row,
                    current,
                    typed,
                    hermes_names: &names,
                    refusal,
                    asking: false,
                },
            ),
        ))
    }
}

/// The typed values a window starts from: what the number is now.
fn typed_of(state: &OrderState, names: &[String]) -> Typed {
    Typed {
        role: state.role,
        hermes: state
            .hermes
            .as_ref()
            .map(|name| name.as_str().to_owned())
            .or_else(|| names.first().cloned())
            .unwrap_or_default(),
        telephones: state
            .phones
            .iter()
            .map(|phone| format!("+{}", phone.digits()))
            .collect::<Vec<_>>()
            .join("\n"),
    }
}

/// `GET /whatsapps/role`: the window, from what the number is now. Nothing is saved.
async fn open(cx: &Cx<'_>, query: Option<&str>) -> Result<Response<Body>, RepoError> {
    let Some(alias) =
        http::query_field(query, "alias").and_then(|alias| NumberAlias::parse(alias.trim()).ok())
    else {
        return Ok(http::see_other("/whatsapps"));
    };
    let Some(number) = cx.number(&alias).await? else {
        return Ok(http::see_other("/whatsapps"));
    };
    let state = cx.state(number.id).await?;
    let typed = typed_of(&state, &cx.hermes_names().await?);
    cx.show(StatusCode::OK, alias.as_str(), &state, &typed, None)
        .await
}

/// `POST /whatsapps/role`.
async fn save(cx: &Cx<'_>, form: &http::Form) -> Result<Response<Body>, RepoError> {
    let Some(alias) = form
        .field("alias")
        .and_then(|alias| NumberAlias::parse(alias.trim()).ok())
    else {
        return Ok(http::see_other("/whatsapps"));
    };
    let Some(number) = cx.number(&alias).await? else {
        return Ok(http::see_other("/whatsapps"));
    };
    let Some(role) = form
        .field("role")
        .and_then(|role| NumberRole::parse(role.trim()))
    else {
        return Ok(http::plain(
            StatusCode::BAD_REQUEST,
            "The form was not read.\n",
        ));
    };
    let alias_text = alias.as_str();
    let state = cx.state(number.id).await?;
    let typed = Typed {
        role,
        hermes: form
            .field("hermes")
            .map(|hermes| hermes.trim().to_owned())
            .unwrap_or_default(),
        telephones: form
            .field("telephones")
            .map(|text| lf_breaks(&text))
            .unwrap_or_default(),
    };
    // "Go back", and the X of the window that asks: the window again, with what was typed.
    if form.field("back").is_some() {
        return cx
            .show(StatusCode::OK, alias_text, &state, &typed, None)
            .await;
    }
    let now = cx.hub.now_ms();
    if role == NumberRole::Public {
        // Public service closes the door: saved at once, and the list goes with it.
        if state.role == NumberRole::Public {
            return Ok(http::see_other("/whatsapps"));
        }
        let written = cx
            .admin
            .number_role_set(
                cx.hub.vault(),
                alias_text,
                NumberRole::Public,
                None,
                &[],
                now,
            )
            .await;
        return finish(cx, written, alias_text, &state, &typed).await;
    }
    // Orders: the Hermes, the telephones, then what the hub refuses, then the question.
    let Some(hermes) = HermesName::parse(&typed.hermes).ok() else {
        return cx
            .show(
                Refusal::NoHermes.status(),
                alias_text,
                &state,
                &typed,
                Some(&Refusal::NoHermes),
            )
            .await;
    };
    let lines: Vec<String> = typed
        .lines()
        .into_iter()
        .map(|(_, line)| line.to_owned())
        .collect();
    if typed.bad_line().is_some() || lines.len() > MAX_LISTED {
        return cx
            .show(
                StatusCode::UNPROCESSABLE_ENTITY,
                alias_text,
                &state,
                &typed,
                None,
            )
            .await;
    }
    if let Some(refused) = repo::order_number::check(
        cx.hub.pool(),
        cx.organization,
        &alias,
        Some(&hermes),
        lines.len(),
    )
    .await?
    {
        let refusal = Refusal::of_repo(&refused, hermes.as_str());
        return cx
            .show(refusal.status(), alias_text, &state, &typed, Some(&refusal))
            .await;
    }
    let phones = crate::admin::role::parse_phones(&lines)
        .map(repo::order_number::normalized)
        .unwrap_or_default();
    let unchanged = state.role == NumberRole::Orders
        && state.hermes.as_ref() == Some(&hermes)
        && state.phones.len() == phones.len()
        && state
            .phones
            .iter()
            .zip(&phones)
            .all(|(a, b)| a.digits() == b.digits());
    if unchanged {
        return Ok(http::see_other("/whatsapps"));
    }
    if form.field("confirmed").is_none() {
        let (frame, page) = cx.page().await?;
        let Some(row) = page.rows.iter().find(|row| row.alias == alias_text) else {
            return Ok(http::see_other("/whatsapps"));
        };
        let names = cx.hermes_names().await?;
        return Ok(http::page(
            StatusCode::OK,
            confirm_page(
                &frame,
                &page,
                &Window {
                    row,
                    current: &state,
                    typed: &typed,
                    hermes_names: &names,
                    refusal: None,
                    asking: true,
                },
                phones.len(),
            ),
        ));
    }
    let written = cx
        .admin
        .number_role_set(
            cx.hub.vault(),
            alias_text,
            NumberRole::Orders,
            Some(hermes.as_str()),
            &lines,
            now,
        )
        .await;
    finish(cx, written, alias_text, &state, &typed).await
}

/// What the write came to: the list again with a line that says it, or the window again with the
/// sentence of the rule that refused.
async fn finish(
    cx: &Cx<'_>,
    written: Result<admin::role::RoleOutcome, AdminError>,
    alias: &str,
    state: &OrderState,
    typed: &Typed,
) -> Result<Response<Body>, RepoError> {
    match written {
        // The address names the number, never a telephone: the list says what the save left.
        Ok(_) => Ok(http::see_other_to(&format!(
            "/whatsapps?role_saved={alias}"
        ))),
        Err(error) => {
            let refusal = Refusal::of_error(&error);
            cx.show(refusal.status(), alias, state, typed, Some(&refusal))
                .await
        }
    }
}

/// The line above the list after a save of a role, from the number the address names. Only reads.
pub(super) async fn saved(
    hub: &Hub,
    organization: ResolvedOrg,
    query: Option<&str>,
) -> Result<Option<StatusLine>, RepoError> {
    let Some(alias) = http::query_field(query, "role_saved")
        .and_then(|alias| NumberAlias::parse(alias.trim()).ok())
    else {
        return Ok(None);
    };
    let Some(number) = repo::number::by_alias(hub.pool(), organization, &alias).await? else {
        return Ok(None);
    };
    let lines = repo::order_number::lines(hub.pool(), organization).await?;
    let Some(line) = lines.iter().find(|line| line.number == number.id) else {
        return Ok(None);
    };
    let alias_text = alias.as_str().to_owned();
    Ok(Some(match (&line.role, &line.hermes) {
        (NumberRole::Orders, Some(hermes)) => StatusLine {
            kind: StatusKind::Done(Tone::Ok),
            sentence: SAVED_ORDERS,
            texts: vec![
                ("alias", alias_text),
                ("hermes", hermes.as_str().to_owned()),
                ("n", line.listed.to_string()),
            ],
            codes: Vec::new(),
        },
        (NumberRole::Public, _) => StatusLine {
            kind: StatusKind::Done(Tone::Ok),
            sentence: SAVED_PUBLIC,
            texts: vec![("alias", alias_text)],
            codes: Vec::new(),
        },
        _ => return Ok(None),
    }))
}

/// Answers a request for `/whatsapps/role`. The request already named the panel and, when it
/// writes, came from a page of the panel.
pub(super) async fn answer(
    hub: &Hub,
    panel: &PanelState,
    parts: &Parts,
    body: Incoming,
) -> Result<Response<Body>, RepoError> {
    let Some((organization, session)) = session_of(hub, panel, &parts.headers).await? else {
        return Ok(http::see_other("/sign-in"));
    };
    let cx = Cx {
        hub,
        organization,
        lang: super::lang_of(&parts.headers),
        admin: admin::Session::of_panel(
            hub.pool().clone(),
            hub.mark().clone(),
            organization,
            session.admin,
        ),
        session: session.id,
    };
    if parts.method == Method::GET {
        return open(&cx, parts.uri.query()).await;
    }
    let form = match http::form(&parts.headers, body).await {
        Ok(form) => form,
        Err(error) => return Ok(http::plain(error.status(), "The form was not read.\n")),
    };
    save(&cx, &form).await
}

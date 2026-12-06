//! The last stage of the guide, Number: the choice between a new number and one moved from
//! WAHA, and the four missions of a new number (14 to 17). The missions of a number moved from
//! WAHA are the ones of `official.rs` itself.

use super::{
    Arg, Html, Page, Said, Seen, Way, button, code_forms, hidden, id_input, k, line, mission_form,
    proof, ready_line, ready_list, section, step, where_,
};

/// How an alias is written, under its field.
const ALIAS_HINT: &str = k(
    "How the panel and the Hermes call this number: lowercase letters, digits, hyphen and underscore, up to 32. An alias is never reused.",
);

/// The two ways, with their sentence and the line under it.
const WAYS: [(Way, &str, &str); 2] = [
    (
        Way::New,
        k("A new number"),
        k("A telephone that is not on WhatsApp on any phone, or that you can take out of it."),
    ),
    (
        Way::Move,
        k("Move a number from WAHA"),
        k(
            "The number leaves WAHA and the WhatsApp app on the phone; its old conversations stay behind.",
        ),
    ),
];

/// The choice: a form of its own that asks the same page again with the way leaned to, so the
/// pips and the count say the truth before the admin goes on.
pub(super) fn choice(html: &mut Html, page: &Page<'_>) {
    let account = page.account().unwrap_or_default();
    html.raw("<p>")
        .fill(
            k("The account {name} is ready. Now add the number people will write to."),
            &[("name", Arg::Text(account))],
        )
        .raw("</p><form class=\"m-sec\" method=\"get\" action=\"/whatsapps/official\" id=\"way-form\"><input type=\"hidden\" name=\"m\" value=\"14\">");
    page.carry.hidden(html);
    html.raw("<fieldset class=\"opt-block\"><legend>")
        .t(k("How do you add the number?"))
        .raw("</legend>");
    for (way, label, hint) in WAYS {
        html.raw("<label class=\"option\"><input type=\"radio\" name=\"c\" value=\"")
            .raw(way.word())
            .raw("\"")
            .raw(if page.choose == Some(way) {
                " checked"
            } else {
                ""
            })
            .raw("><span><b>")
            .t(label)
            .raw("</b><span class=\"opt-hint\">")
            .t(hint)
            .raw("</span></span></label>");
    }
    html.raw("</fieldset><div class=\"m-row\">");
    button(html, true, k("Next mission"));
    html.raw("</div></form>");
    if page.choose == Some(Way::Move) {
        html.raw("<p class=\"hint\">")
            .t(k("Next: 5 missions to move the number."))
            .raw("</p>");
    }
}

/// Mission 14 of a new number: what stands between the admin and the number, and the alias.
pub(super) fn ready(html: &mut Html, page: &Page<'_>) {
    let account = page.account().unwrap_or_default();
    html.raw("<p>")
        .fill(
            k("The account {name} is ready for a number. Before that:"),
            &[("name", Arg::Text(account))],
        )
        .raw("</p>");
    ready_list(html, page.guide, page.mv);
    let named = page.mv.alias.as_deref();
    section(html, k("Name the number"), |html| {
        let bad = matches!(page.said, Said::Sentence(_));
        html.raw("<form class=\"m-sec\" method=\"post\" action=\"/whatsapps/official/alias\" autocomplete=\"off\"><input type=\"hidden\" name=\"m\" value=\"14\">");
        page.carry.hidden(html);
        html.raw("<div class=\"m-row\"><div class=\"field\"><label for=\"f-alias\">")
            .t(k("Alias of the new number"))
            .raw("</label><input id=\"f-alias\" name=\"alias\" maxlength=\"32\" spellcheck=\"false\" autocapitalize=\"none\" autocomplete=\"off\" required value=\"")
            .text(named.unwrap_or_default())
            .raw("\" aria-describedby=\"f-alias-h")
            .raw(if bad { " f-alias-r\" aria-invalid=\"true" } else { "" })
            .raw("\"></div>");
        button(html, named.is_none(), k("Save"));
        html.raw("</div></form><span class=\"hint\" id=\"f-alias-h\">")
            .t(ALIAS_HINT)
            .raw("</span>");
        if let Said::Sentence(sentence) = page.said {
            html.raw("<p class=\"m-result bad\" role=\"status\" id=\"f-alias-r\"><span>")
                .t(sentence)
                .raw("</span></p>");
        } else if let Some(alias) = named {
            html.raw("<p class=\"m-result\" role=\"status\"><span>")
                .fill(
                    k("Saved. The number will be called {alias}."),
                    &[("alias", Arg::Text(alias))],
                )
                .raw("</span></p>");
        }
    });
}

/// Mission 15 of a new number: add the number in Meta, then paste its id.
pub(super) fn meta(html: &mut Html, page: &Page<'_>) {
    let mv = page.mv;
    let alias = mv.alias.as_deref().unwrap_or_default();
    where_(
        html,
        k("Open Phone numbers in WhatsApp Manager"),
        "https://business.facebook.com/latest/whatsapp_manager/phone_numbers/",
        |html| {
            step(
                html,
                k("{a} → {b} → {c} → {d}."),
                &[
                    k("Meta|WhatsApp Manager"),
                    k("Meta|Account tools"),
                    k("Meta|Phone numbers"),
                    k("Meta|Add phone number"),
                ],
            );
            step(
                html,
                k(
                    "Type the display name of mission 11, then the number. Meta sends a code by SMS or call to the phone: type it there.",
                ),
                &[],
            );
            step(
                html,
                k("Open the new number and copy its {a}."),
                &[k("Meta|Phone number ID")],
            );
        },
    );
    let code_asked = matches!(
        page.said,
        Said::Phone(Seen::NotVerified) | Said::CodeSent | Said::CodeRefused(_)
    );
    let bad = matches!(
        page.said,
        Said::Refused(..) | Said::Sentence(_) | Said::Phone(Seen::Declined)
    );
    section(html, k("Paste it in Arauto"), |html| {
        mission_form(html, "/whatsapps/official/phone-check", page);
        hidden(html, "alias", alias);
        html.raw("<div class=\"m-row\">");
        let value = match page.said {
            Said::Refused(..) => None,
            _ => mv.pnid.as_deref(),
        };
        id_input(
            html,
            ("f-real", "pnid"),
            k("Phone number ID"),
            None,
            value,
            bad,
        );
        button(html, !code_asked && !mv.added, k("Check"));
        html.raw("</div></form>");
        page.refusal(html);
        match page.said {
            Said::Phone(Seen::Declined) => line(
                html,
                "m-result bad",
                k(
                    "Meta declined the display name (DECLINED). Change it (mission 11), then Check again.",
                ),
            ),
            Said::Phone(Seen::NotVerified) => line(
                html,
                "m-result wait",
                k("Meta has not verified that this number is yours yet."),
            ),
            Said::CodeSent => line(
                html,
                "m-result",
                k("Meta sent the code to the phone. Type it below."),
            ),
            Said::CodeRefused(code) => {
                html.raw("<p class=\"m-result bad\" role=\"status\"><span>")
                    .fill(
                        k("Meta refused the code (code {code}). Check it, or ask for another."),
                        &[("code", Arg::Text(code.as_str()))],
                    )
                    .raw("</span></p>");
            }
            _ => {}
        }
        if mv.added && !code_asked {
            found(html, page);
        }
        if code_asked && let Some(pnid) = mv.pnid.as_deref() {
            code_forms(html, &page.carry, alias, pnid);
            html.raw("<p class=\"hint\">")
                .t(k("Arauto uses the code once and keeps it nowhere."))
                .raw("</p>");
        }
    });
    proof(
        html,
        "business-phone-numbers/phone-numbers",
        k("The number of your telephone inside Meta. Different from the telephone itself."),
        k("Digits only, about 15."),
    );
}

/// What Meta found: the number, in the list now, unpaired until Meta registers it.
fn found(html: &mut Html, page: &Page<'_>) {
    let alias = page.mv.alias.as_deref().unwrap_or_default();
    html.raw("<p class=\"m-result\" role=\"status\"><span>")
        .fill(
            match page.mv.alias_phone.as_deref() {
                Some(_) => k("Found the number of {alias}: {phone}."),
                None => k("Found the number of {alias}."),
            },
            &[
                ("alias", Arg::Strong(alias)),
                (
                    "phone",
                    Arg::Text(page.mv.alias_phone.as_deref().unwrap_or_default()),
                ),
            ],
        )
        .raw("</span></p>");
    if matches!(page.said, Said::NewFound(true)) {
        line(
            html,
            "m-result wait",
            k("Meta has not verified the display name yet; you can go on."),
        );
    }
    html.raw("<p class=\"hint\">")
        .t(k("Next, Arauto registers it."))
        .raw("</p>");
}

/// Mission 16 of a new number: Meta registers the number with the PIN.
pub(super) fn register(html: &mut Html, page: &Page<'_>) {
    let mv = page.mv;
    let alias = mv.alias.as_deref().unwrap_or_default();
    let done = matches!(page.said, Said::NewRegistered) || mv.moved_at.is_some();
    section(html, k("Two-step PIN"), |html| {
        html.raw(
            "<form class=\"m-sec\" method=\"post\" action=\"/whatsapps/official/register\" autocomplete=\"off\">",
        );
        hidden(html, "alias", alias);
        page.carry.hidden(html);
        let refused = matches!(page.said, Said::RegisterRefused(_));
        html.raw("<div class=\"m-row\"><div class=\"field\"><label for=\"f-pin\">")
            .t(k("PIN (6 digits)"))
            .raw("</label><input id=\"f-pin\" name=\"pin\" class=\"code secret\" type=\"password\" inputmode=\"numeric\" maxlength=\"6\" autocomplete=\"off\" spellcheck=\"false\" required aria-describedby=\"f-pin-h")
            .raw(if refused { " f-pin-r\" aria-invalid=\"true" } else { "" })
            .raw("\"></div>");
        button(html, !done, k("Register the number"));
        html.raw("</div></form><p class=\"hint\" id=\"f-pin-h\">")
            .t(k("If the number already has a two-step PIN, type it. If not, choose 6 digits: they become its PIN. Keep them outside Arauto: Meta asks for them to register again. Arauto does not keep them."))
            .raw("</p>");
        if let Said::RegisterRefused(code) = page.said {
            html.raw("<p class=\"m-result bad\" role=\"status\" id=\"f-pin-r\"><span>")
                .fill(
                    k("Meta refused the registration (code {code}). Check the 6 digits and register again. Nothing was saved."),
                    &[("code", Arg::Text(code.as_str()))],
                )
                .raw("</span></p>");
        } else {
            page.refusal(html);
        }
        if done {
            html.raw("<ul class=\"steps\" role=\"status\">");
            ready_line(html, "ok", k("Registered on Meta's platform."));
            html.raw("<li class=\"ok\"><span>")
                .fill(
                    k("{alias} is on the account {account}: it uses its keys and its templates."),
                    &[
                        ("alias", Arg::Strong(alias)),
                        ("account", Arg::Strong(page.account().unwrap_or_default())),
                    ],
                )
                .raw("</span></li></ul><p class=\"hint\">")
                .t(k("When Meta approves the display name later, Arauto tells you in the alerts: register again, with the same PIN, for people to see the name."))
                .raw("</p>");
        }
    });
    proof(
        html,
        "business-phone-numbers/registration",
        k("Registering turns the number on in Meta's platform, for Arauto."),
        k("Arauto does it; Meta has no button for it."),
    );
}

/// Mission 17 of a new number: a real message both ways.
pub(super) fn message(html: &mut Html, page: &Page<'_>) {
    let mv = page.mv;
    let alias = mv.alias.as_deref().unwrap_or_default();
    if page.answered() {
        html.raw("<div class=\"center\">");
        crate::panel::guide::mascot(html, false);
        html.raw("<h3>")
            .fill(k("{alias} is official"), &[("alias", Arg::Text(alias))])
            .raw("</h3><p class=\"hint\">")
            .fill(
                k("Your message arrived and Arauto's answer reached you. The number is in the list as official · Meta · {account}, Connected, with no Hermes with access yet."),
                &[("account", Arg::Text(page.account().unwrap_or_default()))],
            )
            .raw("</p></div>");
        return;
    }
    section(html, k("1. From your phone"), |html| {
        html.raw("<p>");
        match mv.alias_phone.as_deref() {
            Some(phone) => html.fill(
                k("Write any word to {alias} ({phone}) on WhatsApp."),
                &[("alias", Arg::Strong(alias)), ("phone", Arg::Text(phone))],
            ),
            None => html.fill(
                k("Write any word to {alias} on WhatsApp."),
                &[("alias", Arg::Strong(alias))],
            ),
        }
        .raw("</p>");
        if mv.inbound.is_none() {
            page.refusal(html);
        }
        let late = mv
            .since
            .is_some_and(|since| page.now > since.saturating_add(super::MESSAGE_WAIT_MS));
        if mv.inbound.is_some() {
            html.raw("<ul class=\"steps\" role=\"status\">");
            ready_line(html, "ok", k("Your message arrived, signed by Meta."));
            html.raw("</ul>");
        } else {
            if late {
                line(
                    html,
                    "m-result bad",
                    k(
                        "Nothing has arrived yet. Check that the app is published (mission 10), then write again.",
                    ),
                );
            } else {
                html.raw("<ul class=\"steps\" role=\"status\">");
                ready_line(html, "waiting", k("Waiting for your message…"));
                html.raw("</ul>");
            }
            html.raw("<div class=\"m-row\">");
            super::link_button(
                html,
                &page.carry.go(17, Some(alias), None, mv.since),
                false,
                k("Check again"),
            );
            html.raw("</div>");
        }
    });
    if let Some(chat) = mv.inbound {
        section(html, k("2. Arauto answers"), |html| {
            html.raw("<form method=\"post\" action=\"/whatsapps/official/answer\">");
            hidden(html, "alias", alias);
            hidden(html, "chat", &chat.to_string());
            page.carry.hidden(html);
            if let Some(since) = mv.since {
                hidden(html, "since", &since.to_string());
            }
            button(html, true, k("Send an answer"));
            html.raw("</form>");
            page.refusal(html);
        });
    }
}

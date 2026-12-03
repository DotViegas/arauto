//! What `admin number role` prints (decision 0058, a proposal).
//!
//! A telephone is never printed: the line says how many are on the list. The command never
//! asks, because an agent runs it: the risk sentence S2, the one the user approved word for word
//! for the confirm window of the panel, is printed on every save that makes a number take
//! orders.

use super::Report;
use crate::admin::role::RoleOutcome;
use crate::repo::number::NumberRole;
use crate::repo::order_number::OrderState;

/// S2, the risk sentence of an order number, word for word as the user approved it.
#[must_use]
pub fn risk_sentence(hermes: &str) -> String {
    format!(
        "Every message from a telephone on this list becomes an order for {hermes}, which acts \
         on it with the tools it has. A wrong telephone gives orders to a stranger. Only \
         {hermes} can use this number while it takes orders."
    )
}

/// S4, the risk sentence of a number with both uses, word for word as the user approved it.
#[must_use]
pub fn risk_sentence_both(hermes: &str) -> String {
    format!(
        "Every message from a telephone on this list becomes an order for {hermes}, which acts \
         on it with the tools it has. Everyone else who writes to this number is served by the \
         same Hermes, as the public. A wrong telephone gives orders to a stranger. Only \
         {hermes} can use this number while it takes orders."
    )
}

/// One line that says what the number is for, and how many telephones give orders.
fn summary(alias: &str, state: &OrderState) -> String {
    match (state.role, &state.hermes) {
        (NumberRole::Public, _) => format!(
            "{alias}: public service. Anyone can write there; what people write is data, never \
             an order.\n"
        ),
        (NumberRole::Orders, Some(hermes)) => {
            let listed = state.phones.len();
            format!(
                "{alias}: orders for {hermes}. Telephones on the list: {listed}.{}\n",
                if listed == 0 {
                    " With an empty list nothing on this number is an order."
                } else {
                    ""
                }
            )
        }
        (NumberRole::Both, Some(hermes)) => {
            let listed = state.phones.len();
            format!(
                "{alias}: public service and orders for {hermes}. Telephones on the list: \
                 {listed}.{}\n",
                if listed == 0 {
                    " With an empty list nothing on this number is an order."
                } else {
                    ""
                }
            )
        }
        (NumberRole::Both, None) => format!(
            "{alias}: public service and orders, but its Hermes is gone: nobody is woken there. \
             To choose another, first set it to public service with `arauto-hub admin number \
             role {alias} public`: its list is cleared.\n"
        ),
        (NumberRole::Orders, None) => format!(
            "{alias}: takes orders, but its Hermes is gone: nothing on this number is an order. \
             Choose a Hermes with `arauto-hub admin number role {alias} orders --hermes NAME`.\n"
        ),
    }
}

/// `admin number steps ALIAS [on|off]`, shown or changed.
#[must_use]
pub fn steps(result: &crate::admin::role::StepsResult) -> Report {
    let mut text = String::new();
    if result.asked && !result.written {
        text.push_str("Nothing changed: the number was already so.\n");
    } else if result.written {
        text.push_str("Recorded.\n");
    }
    let alias = &result.alias;
    if result.on {
        text.push_str(&format!("{alias}: steps are shown in the order chats.\n"));
    } else {
        text.push_str(&format!("{alias}: steps are not shown.\n"));
    }
    Report::done(text)
}

/// `admin number role ALIAS ...`, shown or changed. `asked` says that a role was given.
#[must_use]
pub fn role(outcome: &RoleOutcome, asked: bool) -> Report {
    let mut text = String::new();
    if asked && !outcome.written {
        text.push_str("Nothing changed: the number was already so.\n");
    } else if outcome.written {
        text.push_str("Recorded.\n");
    }
    text.push_str(&summary(&outcome.alias, &outcome.after));
    if outcome.written
        && outcome.after.role.takes_orders()
        && let Some(hermes) = &outcome.after.hermes
    {
        if outcome.after.role == NumberRole::Both {
            text.push_str(&risk_sentence_both(hermes.as_str()));
        } else {
            text.push_str(&risk_sentence(hermes.as_str()));
        }
        text.push('\n');
        text.push_str(&format!(
            "If {hermes} also has its own WhatsApp link on this number, turn it off: every \
             message would wake {hermes} twice. Arauto cannot check this.\n"
        ));
    }
    if outcome.written
        && outcome.before.role == NumberRole::Both
        && outcome.after.role == NumberRole::Orders
    {
        let alias = &outcome.alias;
        text.push_str(&format!(
            "From now on only the telephones on the list are answered on {alias}. Anyone else \
             gets no reply and wakes nobody.\n"
        ));
    }
    if outcome.written
        && outcome.before.role.takes_orders()
        && outcome.after.role == NumberRole::Public
    {
        let alias = &outcome.alias;
        text.push_str(&match outcome.before.hermes.as_ref() {
            Some(hermes) => format!(
                "From now on every message on {alias} is data again, and its list of telephones is \
                 cleared. Order conversations already in {hermes} stay there.\n"
            ),
            None => format!(
                "From now on every message on {alias} is data again, and its list of telephones is \
                 cleared.\n"
            ),
        });
    }
    Report::done(text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::Phone;
    use arauto_protocol::names::HermesName;

    fn state(role: NumberRole, hermes: Option<&str>, phones: &[&str]) -> OrderState {
        OrderState {
            role,
            hermes: hermes.map(|name| HermesName::parse(name).unwrap()),
            phones: phones.iter().map(|p| Phone::parse(p).unwrap()).collect(),
            show_steps: false,
        }
    }

    fn outcome(before: OrderState, after: OrderState, written: bool) -> RoleOutcome {
        RoleOutcome {
            alias: "line-2".to_owned(),
            before,
            after,
            written,
        }
    }

    /// S2, byte for byte as the user approved it (decision 0058): the command prints it on every
    /// save that makes a number take orders, and never a telephone.
    #[test]
    fn a_save_for_orders_prints_the_approved_risk_sentence_and_no_telephone() {
        let done = outcome(
            state(NumberRole::Public, None, &[]),
            state(
                NumberRole::Orders,
                Some("ana"),
                &["+5511900000101", "+5511900000102"],
            ),
            true,
        );
        let text = role(&done, true).text;
        assert!(text.contains(
            "Every message from a telephone on this list becomes an order for ana, which acts on it with the tools it has. A wrong telephone gives orders to a stranger. Only ana can use this number while it takes orders.\n"
        ), "{text}");
        assert!(text.contains("Telephones on the list: 2."), "{text}");
        assert!(
            text.contains(
                "turn it off: every message would wake ana twice. Arauto cannot check this."
            ),
            "{text}"
        );
        assert!(
            !text.contains("5511900000101") && !text.contains("5511900000102"),
            "{text}"
        );
    }

    #[test]
    fn orders_to_public_says_the_list_was_cleared_and_shows_nothing_to_confirm() {
        let done = outcome(
            state(NumberRole::Orders, Some("ana"), &["+5511900000101"]),
            state(NumberRole::Public, None, &[]),
            true,
        );
        let text = role(&done, true).text;
        assert!(text.contains(
            "From now on every message on line-2 is data again, and its list of telephones is cleared. Order conversations already in ana stay there.\n"
        ), "{text}");
        assert!(!text.contains("Every message from a telephone"), "{text}");
    }

    #[test]
    fn showing_a_role_changes_nothing_and_says_nothing_of_risk() {
        let shown = outcome(
            state(NumberRole::Orders, Some("ana"), &["+5511900000101"]),
            state(NumberRole::Orders, Some("ana"), &["+5511900000101"]),
            false,
        );
        let text = role(&shown, false).text;
        assert_eq!(text, "line-2: orders for ana. Telephones on the list: 1.\n");
    }
}

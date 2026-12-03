//! `arauto-hub admin number role ALIAS ...`: what a number is for (decision 0058, a proposal).
//!
//! Public service, or orders for one Hermes from the telephones of a list. The panel and this
//! command go through the one function [`Session::number_role_set`]: the same rules, the same
//! refusals and the same audit. The command never asks: an agent runs it. It prints the risk
//! instead (`render::role`). A telephone typed here is never printed back.

use arauto_protocol::names::{HermesName, NumberAlias};

use super::{AdminError, Session};
use crate::engine::Phone;
use crate::repo;
use crate::repo::number::NumberRole;
use crate::repo::order_number::{Basis, OrderState, Refusal, SetOutcome};
use crate::vault::Vault;

fn alias_of(text: &str) -> Result<NumberAlias, AdminError> {
    NumberAlias::parse(text.trim()).map_err(AdminError::InvalidAlias)
}

/// What the command did, for what it prints.
#[derive(Debug, Clone)]
pub struct RoleOutcome {
    /// The alias of the number.
    pub alias: String,
    /// What the number was before the command.
    pub before: OrderState,
    /// What it is now.
    pub after: OrderState,
    /// Whether something was written (false when only shown, or when nothing changed).
    pub written: bool,
}

/// The sentence a refusal of [`Session::number_role_set`] says, as an error. One place, so the
/// panel and the command refuse in the same words.
fn refusal(alias: &str, hermes: Option<&HermesName>, refused: Refusal) -> AdminError {
    let alias = alias.to_owned();
    // A refusal about the verbs of a Hermes always has the Hermes: the name is never empty here.
    let hermes_text = hermes.map_or_else(String::new, |name| name.as_str().to_owned());
    match refused {
        Refusal::Official => AdminError::OrdersOnOfficial,
        Refusal::NoHermes => AdminError::OrderNumberNoHermes,
        Refusal::TooMany => AdminError::OrderListTooMany,
        Refusal::StepsNeedOrders => AdminError::StepsNeedOrders,
        Refusal::OthersHaveAccess(others) => AdminError::OrderNumberOthers {
            alias,
            others: others
                .iter()
                .map(HermesName::as_str)
                .collect::<Vec<_>>()
                .join(", "),
        },
        Refusal::HermesNeeds(missing) => AdminError::OrderNumberVerbs {
            alias,
            hermes: hermes_text,
            missing: missing.join(", "),
        },
        Refusal::InOrdersRecord(named) => AdminError::OrderNumberInRecord {
            alias,
            hermes: named.as_str().to_owned(),
        },
    }
}

/// The telephones of an edit, parsed: a text that is not one refuses the whole command.
///
/// # Errors
/// [`AdminError::InvalidPhone`].
pub fn parse_phones(texts: &[String]) -> Result<Vec<Phone>, AdminError> {
    texts
        .iter()
        .filter(|text| !text.trim().is_empty())
        .map(|text| Phone::parse(text).map_err(|_| AdminError::InvalidPhone))
        .collect()
}

impl Session {
    /// `admin number role ALIAS`: what the number is for now.
    ///
    /// # Errors
    /// [`AdminError::InvalidAlias`], [`AdminError::NoSuchNumber`].
    pub async fn number_role_show(
        &self,
        vault: &Vault,
        alias: &str,
    ) -> Result<RoleOutcome, AdminError> {
        let alias = alias_of(alias)?;
        let number = repo::number::by_alias(&self.pool, self.organization, &alias)
            .await?
            .ok_or(AdminError::NoSuchNumber)?;
        let key = repo::device::organization_key(&self.pool, self.organization, vault).await?;
        let state = repo::order_number::get(&self.pool, self.organization, &key, number.id).await?;
        Ok(RoleOutcome {
            alias: alias.as_str().to_owned(),
            before: state.clone(),
            after: state,
            written: false,
        })
    }

    /// `admin number role ALIAS public|orders --hermes NAME --telephone ...`: the role of a
    /// number, the Hermes that takes the orders and the list of telephones that give them,
    /// replaced whole in one security write. `public` clears the list and the Hermes.
    ///
    /// # Errors
    /// [`AdminError::NoSuchNumber`], [`AdminError::NoSuchHermes`], [`AdminError::InvalidPhone`];
    /// the refusals of the role ([`AdminError::OrdersOnOfficial`] and the others);
    /// [`AdminError::Restored`].
    pub async fn number_role_set(
        &self,
        vault: &Vault,
        alias: &str,
        role: NumberRole,
        hermes: Option<&str>,
        telephones: &[String],
        now: i64,
    ) -> Result<RoleOutcome, AdminError> {
        self.number_role_set_bound(vault, alias, role, hermes, telephones, None, None, now)
            .await
    }

    /// [`Self::number_role_set`] for a confirm window: `basis` says, inside the write, whether
    /// the state the window was drawn from is the state of the number. A different one writes
    /// nothing and is [`AdminError::RoleStale`].
    ///
    /// # Errors
    /// As [`Self::number_role_set`], and [`AdminError::RoleStale`].
    #[allow(clippy::too_many_arguments)]
    pub async fn number_role_set_bound(
        &self,
        vault: &Vault,
        alias: &str,
        role: NumberRole,
        hermes: Option<&str>,
        telephones: &[String],
        steps: Option<bool>,
        basis: Option<Basis<'_>>,
        now: i64,
    ) -> Result<RoleOutcome, AdminError> {
        let alias = alias_of(alias)?;
        let hermes = hermes
            .map(|name| HermesName::parse(name.trim()).map_err(|_| AdminError::NoSuchHermes))
            .transpose()?;
        let phones = parse_phones(telephones)?;
        let key = repo::device::organization_key(&self.pool, self.organization, vault).await?;
        let outcome = repo::order_number::set_role(
            &self.pool,
            &self.mark,
            self.organization,
            &self.admin,
            &key,
            &alias,
            role,
            hermes.as_ref(),
            phones,
            steps,
            basis,
            now,
        )
        .await?;
        match outcome {
            SetOutcome::Set { before, after } => Ok(RoleOutcome {
                alias: alias.as_str().to_owned(),
                before,
                after,
                written: true,
            }),
            SetOutcome::Unchanged(state) => Ok(RoleOutcome {
                alias: alias.as_str().to_owned(),
                before: state.clone(),
                after: state,
                written: false,
            }),
            SetOutcome::NoSuchNumber => Err(AdminError::NoSuchNumber),
            SetOutcome::NoSuchHermes => Err(AdminError::NoSuchHermes),
            SetOutcome::Stale => Err(AdminError::RoleStale),
            SetOutcome::Refused(refused) => Err(refusal(alias.as_str(), hermes.as_ref(), refused)),
        }
    }
}

/// What `number steps` did, for what it prints.
#[derive(Debug, Clone)]
pub struct StepsResult {
    /// The alias of the number.
    pub alias: String,
    /// Whether the steps are shown now.
    pub on: bool,
    /// Whether something was written (false when only shown, or when nothing changed).
    pub written: bool,
    /// Whether it was asked to change.
    pub asked: bool,
}

impl Session {
    /// `admin number steps ALIAS [on|off]`: the steps of the order runs of a number, shown or
    /// changed, in the one write the panel uses too.
    ///
    /// # Errors
    /// [`AdminError::InvalidAlias`], [`AdminError::NoSuchNumber`], [`AdminError::StepsNeedOrders`],
    /// [`AdminError::Restored`].
    pub async fn number_steps_set(
        &self,
        alias: &str,
        on: Option<bool>,
        now: i64,
    ) -> Result<StepsResult, AdminError> {
        let alias = alias_of(alias)?;
        let outcome = repo::order_number::set_steps(
            &self.pool,
            &self.mark,
            self.organization,
            &self.admin,
            &alias,
            on,
            now,
        )
        .await?;
        let asked = on.is_some();
        match outcome {
            repo::order_number::StepsOutcome::Set(state) => Ok(StepsResult {
                alias: alias.as_str().to_owned(),
                on: state,
                written: true,
                asked,
            }),
            repo::order_number::StepsOutcome::Unchanged(state) => Ok(StepsResult {
                alias: alias.as_str().to_owned(),
                on: state,
                written: false,
                asked,
            }),
            repo::order_number::StepsOutcome::NoSuchNumber => Err(AdminError::NoSuchNumber),
            repo::order_number::StepsOutcome::NeedsOrders => Err(AdminError::StepsNeedOrders),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// R1 and R2, byte for byte as the user approved them (decision 0058).
    #[test]
    fn the_approved_refusals_are_said_word_for_word() {
        assert_eq!(
            AdminError::OrdersOnOfficial.to_string(),
            "Only a number on WAHA can take orders. A number on the official API serves the \
             public. Nothing was changed."
        );
        assert_eq!(
            AdminError::MoveOrderNumber {
                alias: "line-2".to_owned(),
                hermes: "ana".to_owned()
            }
            .to_string(),
            "line-2 takes orders for ana. Set it to Public service before moving it to the \
             official API. Nothing was changed."
        );
    }

    #[test]
    fn the_other_refusals_name_the_conflict() {
        let ana = HermesName::parse("ana").unwrap();
        let bento = HermesName::parse("bento").unwrap();
        let said = |refused| refusal("line-2", Some(&ana), refused).to_string();
        assert_eq!(
            said(Refusal::OthersHaveAccess(vec![bento.clone()])),
            "bento also has access to line-2. A number that takes orders belongs to one Hermes: \
             remove that access first. Nothing was changed."
        );
        assert_eq!(
            said(Refusal::HermesNeeds(vec!["Send", "Be woken"])),
            "ana needs Read, Send and Be woken on line-2 to take orders there. Missing: Send, Be \
             woken. Nothing was changed."
        );
        assert_eq!(
            said(Refusal::InOrdersRecord(bento)),
            "line-2 is in the WhatsApp orders record of bento (action Orders). A number in that \
             record cannot take orders through Arauto: clear it there first. Nothing was \
             changed."
        );
    }
}

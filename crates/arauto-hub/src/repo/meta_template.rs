//! The cache of the templates of an official engine's Messaging account (decision 0057;
//! criteria C11): what supervision last read from Meta, refreshed every 5 minutes and once more
//! when a Hermes names a template the cache does not have (at most once per engine every
//! [`MISS_REFRESH_MS`]).
//!
//! Templates are created on Meta by another system; the hub only reads them. A template is
//! **usable** in this version when its header is none, a text or an image and it has no
//! buttons. Its body and footer are business-written text approved by Meta: data, given to a
//! Hermes as a tool result, never placed in a sentence of the hub.

use sqlx::postgres::PgPool;
use uuid::Uuid;

use super::RepoError;
use crate::db::ResolvedOrg;

/// The least time between two refreshes of the cache for a template it did not have.
pub const MISS_REFRESH_MS: i64 = 30_000;

/// How a template takes its variables.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParameterFormat {
    /// `{{1}}`, `{{2}}`: a list, in order.
    Positional,
    /// `{{first_name}}`: an object by name.
    Named,
}

impl ParameterFormat {
    /// The word stored and shown.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            ParameterFormat::Positional => "positional",
            ParameterFormat::Named => "named",
        }
    }
}

/// The header of a template.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Header {
    /// No header.
    None,
    /// A text header.
    Text,
    /// An image header: the Hermes gives its address at each send.
    Image,
    /// A video, a document or a location: not usable in this version.
    Other,
}

impl Header {
    /// The word stored and shown.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Header::None => "none",
            Header::Text => "text",
            Header::Image => "image",
            Header::Other => "other",
        }
    }

    fn of(word: &str) -> Self {
        match word {
            "none" => Header::None,
            "text" => Header::Text,
            "image" => Header::Image,
            _ => Header::Other,
        }
    }
}

/// A template as the cache keeps it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Template {
    /// Its name.
    pub name: String,
    /// Its language, like `pt_BR`.
    pub language: String,
    /// MARKETING, UTILITY or AUTHENTICATION.
    pub category: String,
    /// Meta's status: APPROVED, PENDING, REJECTED, PAUSED, DISABLED...
    pub status: String,
    /// How it takes its variables.
    pub parameter_format: ParameterFormat,
    /// Its header.
    pub header: Header,
    /// Whether this version can send it: a header of none, text or image, and no buttons.
    pub usable: bool,
    /// Its body, as the business wrote it.
    pub body: String,
    /// How many variables the body has.
    pub body_variables: u8,
    /// Their names, for a named template.
    pub variable_names: Vec<String>,
    /// Its footer.
    pub footer: Option<String>,
    /// Meta's quality of it.
    pub quality: Option<String>,
}

impl Template {
    /// Whether a Hermes may send it now: approved and usable.
    #[must_use]
    pub fn sendable(&self) -> bool {
        self.usable && self.status == "APPROVED"
    }
}

type Row = (
    String,
    String,
    String,
    String,
    String,
    String,
    bool,
    String,
    i32,
    Vec<String>,
    Option<String>,
    Option<String>,
);

fn of_row(row: Row) -> Template {
    let (
        name,
        language,
        category,
        status,
        format,
        header,
        usable,
        body,
        count,
        names,
        footer,
        quality,
    ) = row;
    Template {
        name,
        language,
        category,
        status,
        parameter_format: if format == "named" {
            ParameterFormat::Named
        } else {
            ParameterFormat::Positional
        },
        header: Header::of(&header),
        usable,
        body,
        body_variables: u8::try_from(count).unwrap_or(0),
        variable_names: names,
        footer,
        quality,
    }
}

const COLUMNS: &str = "name, language, category, status, parameter_format, header, usable, body, \
                       body_variables, variable_names, footer, quality";

/// Replaces the cache of `engine` with `templates`, read at `now`, in one write.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn replace(
    pool: &PgPool,
    organization: ResolvedOrg,
    engine: Uuid,
    templates: &[Template],
    now: i64,
) -> Result<(), RepoError> {
    let mut transaction = pool.begin().await?;
    // What the cache said before: a template Meta paused or disabled since is told to the admin,
    // once per change (requirements of the update, section 3.2).
    let before: Vec<(String, String, String)> = sqlx::query_as(
        "SELECT name, language, status FROM meta_template \
         WHERE organization_id = $1 AND engine_id = $2",
    )
    .bind(organization.id())
    .bind(engine)
    .fetch_all(&mut *transaction)
    .await?;
    for template in templates {
        let stopped = matches!(template.status.as_str(), "PAUSED" | "DISABLED");
        let was = before
            .iter()
            .find(|(name, language, _)| *name == template.name && *language == template.language)
            .map(|(_, _, status)| status.as_str());
        if stopped && was.is_some_and(|was| was != template.status) {
            super::alert::raise(
                &mut transaction,
                organization,
                now,
                &super::alert::NewAlert {
                    kind: super::alert::AlertKind::OfficialTemplatePaused,
                    hermes: None,
                    device: None,
                    details: super::alert::AlertDetails::new()
                        .template(&template.name, &template.language)
                        .word(
                            "status",
                            if template.status == "PAUSED" {
                                "paused"
                            } else {
                                "disabled"
                            },
                        ),
                },
            )
            .await?;
        }
    }
    sqlx::query("DELETE FROM meta_template WHERE organization_id = $1 AND engine_id = $2")
        .bind(organization.id())
        .bind(engine)
        .execute(&mut *transaction)
        .await?;
    for template in templates {
        sqlx::query(
            "INSERT INTO meta_template (organization_id, engine_id, name, language, category, \
                                        status, parameter_format, header, usable, body, \
                                        body_variables, variable_names, footer, quality, \
                                        fetched_at) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15) \
             ON CONFLICT (engine_id, name, language) DO NOTHING",
        )
        .bind(organization.id())
        .bind(engine)
        .bind(&template.name)
        .bind(&template.language)
        .bind(&template.category)
        .bind(&template.status)
        .bind(template.parameter_format.as_str())
        .bind(template.header.as_str())
        .bind(template.usable)
        .bind(&template.body)
        .bind(i32::from(template.body_variables))
        .bind(&template.variable_names)
        .bind(&template.footer)
        .bind(&template.quality)
        .bind(now)
        .execute(&mut *transaction)
        .await?;
    }
    sqlx::query(
        "UPDATE engine_meta SET templates_at = $3 WHERE organization_id = $1 AND engine_id = $2",
    )
    .bind(organization.id())
    .bind(engine)
    .bind(now)
    .execute(&mut *transaction)
    .await?;
    transaction.commit().await?;
    Ok(())
}

/// The templates a Hermes may send through `engine`, in `language` when it is given, by name,
/// with when the cache was read.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn sendable(
    pool: &PgPool,
    organization: ResolvedOrg,
    engine: Uuid,
    language: Option<&str>,
) -> Result<(Vec<Template>, Option<i64>), RepoError> {
    let rows: Vec<Row> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT {COLUMNS} FROM meta_template \
         WHERE organization_id = $1 AND engine_id = $2 AND usable AND status = 'APPROVED' \
           AND ($3::TEXT IS NULL OR language = $3) \
         ORDER BY name, language"
    )))
    .bind(organization.id())
    .bind(engine)
    .bind(language)
    .fetch_all(pool)
    .await?;
    let fetched: Option<i64> = sqlx::query_scalar(
        "SELECT templates_at FROM engine_meta WHERE organization_id = $1 AND engine_id = $2",
    )
    .bind(organization.id())
    .bind(engine)
    .fetch_optional(pool)
    .await?
    .flatten();
    Ok((rows.into_iter().map(of_row).collect(), fetched))
}

/// Every template of the cache of `engine`, whatever its status, by name, with when the cache
/// was read: what mission 13 of the guide shows.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn all(
    pool: &PgPool,
    organization: ResolvedOrg,
    engine: Uuid,
) -> Result<(Vec<Template>, Option<i64>), RepoError> {
    let rows: Vec<Row> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT {COLUMNS} FROM meta_template \
         WHERE organization_id = $1 AND engine_id = $2 ORDER BY name, language"
    )))
    .bind(organization.id())
    .bind(engine)
    .fetch_all(pool)
    .await?;
    let fetched: Option<i64> = sqlx::query_scalar(
        "SELECT templates_at FROM engine_meta WHERE organization_id = $1 AND engine_id = $2",
    )
    .bind(organization.id())
    .bind(engine)
    .fetch_optional(pool)
    .await?
    .flatten();
    Ok((rows.into_iter().map(of_row).collect(), fetched))
}

/// The template `name` in `language` of `engine`, whatever its status.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn find(
    pool: &PgPool,
    organization: ResolvedOrg,
    engine: Uuid,
    name: &str,
    language: &str,
) -> Result<Option<Template>, RepoError> {
    let row: Option<Row> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT {COLUMNS} FROM meta_template \
         WHERE organization_id = $1 AND engine_id = $2 AND name = $3 AND language = $4"
    )))
    .bind(organization.id())
    .bind(engine)
    .bind(name)
    .bind(language)
    .fetch_optional(pool)
    .await?;
    Ok(row.map(of_row))
}

/// Takes the right to refresh the cache of `engine` for a miss, at `now`: `false` when one was
/// taken less than [`MISS_REFRESH_MS`] ago.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn take_miss_refresh(
    pool: &PgPool,
    organization: ResolvedOrg,
    engine: Uuid,
    now: i64,
) -> Result<bool, RepoError> {
    let taken: Option<Uuid> = sqlx::query_scalar(
        "UPDATE engine_meta SET templates_miss_at = $3 \
         WHERE organization_id = $1 AND engine_id = $2 \
           AND (templates_miss_at IS NULL OR templates_miss_at <= $3 - $4) \
         RETURNING engine_id",
    )
    .bind(organization.id())
    .bind(engine)
    .bind(now)
    .bind(MISS_REFRESH_MS)
    .fetch_optional(pool)
    .await?;
    Ok(taken.is_some())
}

/// How many templates of `engine` a Hermes may send now.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn approved_count(
    pool: &PgPool,
    organization: ResolvedOrg,
    engine: Uuid,
) -> Result<i64, RepoError> {
    Ok(sqlx::query_scalar(
        "SELECT count(*) FROM meta_template \
         WHERE organization_id = $1 AND engine_id = $2 AND usable AND status = 'APPROVED'",
    )
    .bind(organization.id())
    .bind(engine)
    .fetch_one(pool)
    .await?)
}

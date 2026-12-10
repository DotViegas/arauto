//! Configuration of the hub, from environment variables (`docs/15-mvp.md`, section 4).
//!
//! | Variable | For what |
//! |---|---|
//! | `ARAUTO_DATABASE_URL` | The PostgreSQL database. |
//! | `ARAUTO_DATA_DIR` | The folder of the master key and of the audit mark, outside the volume of the database. |
//! | `ARAUTO_LISTEN` | The address of the port of the connectors. |
//! | `ARAUTO_LISTEN_INTERNAL` | The address of the internal port (health, engine events), never published. |
//! | `ARAUTO_PUBLIC_URL` | The address of the hub that goes in the block. |
//! | `ARAUTO_CLIENT_IP_SOURCE` | Where the address of a connector comes from: `socket` or `forwarded`. |
//! | `ARAUTO_TRUSTED_PROXIES` | With `forwarded`: the proxies whose word is taken, as addresses or networks. |
//! | `ARAUTO_ALLOW_UNSAFE_DB` | `1` lets the hub start on a database with `fsync` off. For tests only. |
//! | `ARAUTO_LISTEN_PANEL` | Optional: the address of the port of the panel. Without it there is no panel. |
//! | `ARAUTO_PANEL_URL` | With the panel: the address the admin opens it at, in the browser. |
//! | `ARAUTO_ENGINE_URL` | Optional, with the next two: where the hub reaches the engine that the installation brings. |
//! | `ARAUTO_ENGINE_EVENTS_URL` | With the engine of the installation: where that engine reaches the internal port. |
//! | `ARAUTO_ENGINE_DIGEST_DIR` | With the engine of the installation: the folder where the hub writes the digest of the engine key. Never the data folder. |
//! | `ARAUTO_DATABASE_PASSWORD` | Optional: `rotate-at-first-access` makes the hub replace the password of its database role with one it draws, right after the first passkey of the panel. Never set, never by itself. |
//! | `ARAUTO_LISTEN_WEBHOOK` | Optional: the address of the port Meta's webhook calls (the official engine). |
//! | `ARAUTO_WEBHOOK_URL` | Optional: the address Meta calls, from outside, on a domain of its own: `https://` and only the name. The port of the webhook opens only with both set. |
//! | `ARAUTO_LISTEN_AGENTS` | Optional: the address of the port the agents of other platforms reach (OAuth and MCP). It needs the panel: the admin approves each sign-in there. |
//! | `ARAUTO_AGENTS_URL` | Optional: the address those agents reach it at, from outside, on a domain of its own: `https://` and only the name. The port opens only with both set. |
//!
//! Each command asks only for what it uses: [`StorageConfig`] for the commands that open the
//! database and the data folder, [`PublicUrl`] for the command that shows the block, and
//! [`ServeConfig`] for the hub itself. Every problem of a command is reported at once, by the
//! name of the variable, and the value of the database address is never repeated: it may
//! carry a password.

use std::fmt;
use std::net::{IpAddr, SocketAddr};
use std::path::{Component, Path, PathBuf};

use crate::db_password::{self, DatabasePasswordError, DatabaseTarget};
use crate::engine::config::{EngineAddress, EventsUrl};

/// The name of each variable.
pub mod names {
    /// The PostgreSQL database.
    pub const DATABASE_URL: &str = "ARAUTO_DATABASE_URL";
    /// The folder of the master key and of the audit mark.
    pub const DATA_DIR: &str = "ARAUTO_DATA_DIR";
    /// The address of the port of the connectors.
    pub const LISTEN: &str = "ARAUTO_LISTEN";
    /// The address of the internal port.
    pub const LISTEN_INTERNAL: &str = "ARAUTO_LISTEN_INTERNAL";
    /// The address of the hub that goes in the block.
    pub const PUBLIC_URL: &str = "ARAUTO_PUBLIC_URL";
    /// Where the address of a connector comes from.
    pub const CLIENT_IP_SOURCE: &str = "ARAUTO_CLIENT_IP_SOURCE";
    /// The proxies whose word is taken.
    pub const TRUSTED_PROXIES: &str = "ARAUTO_TRUSTED_PROXIES";
    /// Lets the hub start on a database that does not force its writes to disk.
    pub const ALLOW_UNSAFE_DB: &str = "ARAUTO_ALLOW_UNSAFE_DB";
    /// The address of the port of the panel. Optional: without it the hub has no panel.
    pub const LISTEN_PANEL: &str = "ARAUTO_LISTEN_PANEL";
    /// The address the admin opens the panel at.
    pub const PANEL_URL: &str = "ARAUTO_PANEL_URL";
    /// Whether the hub replaces the password of its database role by itself.
    pub const DATABASE_PASSWORD: &str = "ARAUTO_DATABASE_PASSWORD";
    /// Where the hub reaches the engine that the installation brings.
    pub const ENGINE_URL: &str = "ARAUTO_ENGINE_URL";
    /// Where the engine that the installation brings reaches the internal port of the hub.
    pub const ENGINE_EVENTS_URL: &str = "ARAUTO_ENGINE_EVENTS_URL";
    /// The folder where the hub writes the digest of the key of that engine.
    pub const ENGINE_DIGEST_DIR: &str = "ARAUTO_ENGINE_DIGEST_DIR";
    /// The address of the port Meta's webhook calls. Optional: without it there is none.
    pub const LISTEN_WEBHOOK: &str = "ARAUTO_LISTEN_WEBHOOK";
    /// The address Meta calls, from outside: what the guided setup shows to paste into Meta.
    pub const WEBHOOK_URL: &str = "ARAUTO_WEBHOOK_URL";
    /// The address of the port the agents of other platforms reach. Optional: without it there
    /// is none.
    pub const LISTEN_AGENTS: &str = "ARAUTO_LISTEN_AGENTS";
    /// The address those agents reach the port at, from outside.
    pub const AGENTS_URL: &str = "ARAUTO_AGENTS_URL";
}

/// The longest folder of the digest of the engine key accepted, in bytes.
const ENGINE_DIGEST_DIR_MAX_LEN: usize = 255;

/// The longest public address accepted.
const PUBLIC_URL_MAX_LEN: usize = 255;

/// The most networks accepted in the list of trusted proxies.
const TRUSTED_PROXIES_MAX: usize = 64;

/// Where the variables are read from. The process environment in the programs; a closure in
/// the tests.
pub trait Lookup {
    /// The value of the variable `name`, when it is set and is valid Unicode.
    fn get(&self, name: &str) -> Option<String>;
}

impl<F: Fn(&str) -> Option<String>> Lookup for F {
    fn get(&self, name: &str) -> Option<String> {
        self(name)
    }
}

/// The environment of the process.
#[derive(Debug, Clone, Copy, Default)]
pub struct ProcessEnv;

impl Lookup for ProcessEnv {
    fn get(&self, name: &str) -> Option<String> {
        std::env::var(name).ok()
    }
}

/// One variable that is missing or wrong.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    /// The variable.
    pub variable: &'static str,
    /// What is wrong and what is expected. Never the value of a secret.
    pub what: String,
}

/// The configuration is not usable. Lists every problem of the command at once.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigError {
    /// Every variable that is missing or wrong, in a fixed order.
    pub problems: Vec<Problem>,
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("the configuration is not usable:")?;
        for problem in &self.problems {
            write!(f, "\n  {}: {}", problem.variable, problem.what)?;
        }
        Ok(())
    }
}

impl std::error::Error for ConfigError {}

/// The address of the database. It may carry a password: it prints `[redacted]`.
#[derive(Clone, PartialEq, Eq)]
pub struct DatabaseUrl(String);

impl DatabaseUrl {
    /// Wraps an address that was already checked elsewhere, or that a test built.
    #[must_use]
    pub fn new(url: String) -> Self {
        Self(url)
    }

    /// The address. Whoever calls this answers for where it goes: never a log or an error.
    #[must_use]
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for DatabaseUrl {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DatabaseUrl([redacted])")
    }
}

/// Whether the hub replaces the password of its database role by itself
/// (`ARAUTO_DATABASE_PASSWORD`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PasswordRotation {
    /// Never by itself: only `arauto-hub admin database rotate-password` replaces it. The
    /// default.
    #[default]
    Never,
    /// Once, right after the first passkey of the installation is registered in the panel,
    /// and only while the data folder keeps no password of its own.
    AtFirstAccess,
}

impl PasswordRotation {
    /// The value of `ARAUTO_DATABASE_PASSWORD` that asks for [`PasswordRotation::AtFirstAccess`].
    pub const AT_FIRST_ACCESS: &'static str = "rotate-at-first-access";
}

/// What every command that touches the state of the hub needs: `init`, `migrate`, `admin`
/// and `serve`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StorageConfig {
    /// The database, as given. Open it with [`crate::db::open`], which uses the password of
    /// the data folder when there is one ([`StorageConfig::database_target`]).
    pub database_url: DatabaseUrl,
    /// The folder of the master key and of the audit mark.
    pub data_dir: PathBuf,
    /// The explicit test option: start even when the database does not force writes to disk.
    pub allow_unsafe_db: bool,
    /// Whether the hub replaces the password of its database role by itself.
    pub password_rotation: PasswordRotation,
}

impl StorageConfig {
    /// Reads `ARAUTO_DATABASE_URL`, `ARAUTO_DATA_DIR`, `ARAUTO_ALLOW_UNSAFE_DB` and
    /// `ARAUTO_DATABASE_PASSWORD`.
    ///
    /// # Errors
    /// [`ConfigError`] with every variable that is missing or wrong.
    pub fn read(env: &impl Lookup) -> Result<Self, ConfigError> {
        let mut problems = Vec::new();
        let storage = read_storage(env, &mut problems);
        finish(storage, problems)
    }

    /// Where the database is reached now: the address of `ARAUTO_DATABASE_URL`, with its
    /// password replaced by the one of `database.secret` when the data folder has that file
    /// ([`crate::db_password`]). The file is read at each call, so a password replaced since
    /// the last one is seen. It blocks the calling thread.
    ///
    /// # Errors
    /// [`DatabasePasswordError::Damaged`] when the file is there and holds no password (its
    /// content is not shown); [`DatabasePasswordError::Address`] when PostgreSQL does not take
    /// the address.
    pub fn database_target(&self) -> Result<DatabaseTarget, DatabasePasswordError> {
        let current = db_password::read_current(&self.data_dir)?;
        db_password::target(&self.database_url, current.as_ref())
    }
}

/// The address of the hub that goes in the block: where the connectors reach the port of the
/// connectors from outside. `https://host[:port]`, or `http://` for this machine only, in
/// development. No path, no query and no user: the paths are fixed by the protocol.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublicUrl {
    secure: bool,
    authority: String,
}

impl PublicUrl {
    /// Reads `ARAUTO_PUBLIC_URL`. Only the command that shows the block and the hub need it.
    ///
    /// # Errors
    /// [`ConfigError`] when the variable is missing or is not such an address.
    pub fn read(env: &impl Lookup) -> Result<Self, ConfigError> {
        let mut problems = Vec::new();
        let url = read_public_url(env, &mut problems);
        finish(url, problems)
    }

    /// Checks an address.
    ///
    /// # Errors
    /// The rule that the text breaks, as a sentence for the person who configures the hub.
    pub fn parse(text: &str) -> Result<Self, &'static str> {
        if text.len() > PUBLIC_URL_MAX_LEN {
            return Err("the address is too long");
        }
        let (secure, rest) = if let Some(rest) = text.strip_prefix("https://") {
            (true, rest)
        } else if let Some(rest) = text.strip_prefix("http://") {
            (false, rest)
        } else {
            return Err("the address starts with https:// (or http:// for this machine only)");
        };
        let authority = rest.strip_suffix('/').unwrap_or(rest);
        if authority.is_empty() {
            return Err("the address has no host");
        }
        if authority.contains(['/', '?', '#', '@', '\\']) {
            return Err("the address is only the host and the port: no path, query or user");
        }
        let (host, port) = split_port(authority);
        if let Some(port) = port
            && !matches!(port.parse::<u16>(), Ok(1..))
        {
            return Err("the port is a number from 1 to 65535");
        }
        if !is_host(host) {
            return Err("the host is a name or an address, in ASCII");
        }
        if !secure && !is_this_machine(host) {
            return Err("http:// is only accepted for 127.0.0.1, [::1] and localhost");
        }
        Ok(Self {
            secure,
            authority: authority.to_ascii_lowercase(),
        })
    }

    /// The address of the websocket of the channel: `wss://host/v1/channel`.
    #[must_use]
    pub fn channel_url(&self) -> String {
        let scheme = if self.secure { "wss" } else { "ws" };
        format!("{scheme}://{}/v1/channel", self.authority)
    }

    /// The address a file of the download list is served at.
    #[must_use]
    pub fn download_url(&self, file: &str) -> String {
        let scheme = if self.secure { "https" } else { "http" };
        format!("{scheme}://{}/v1/download/{file}", self.authority)
    }

    /// The origin, as a browser writes it in the `Origin` header: `https://host[:port]`.
    #[must_use]
    pub fn origin(&self) -> String {
        let scheme = if self.secure { "https" } else { "http" };
        format!("{scheme}://{}", self.authority)
    }

    /// The host and the port, in lowercase, as a browser writes them in the `Host` header.
    #[must_use]
    pub fn authority(&self) -> &str {
        &self.authority
    }

    /// Whether the address is `https://`. Only `http://` on this machine is not.
    #[must_use]
    pub const fn is_secure(&self) -> bool {
        self.secure
    }
}

/// A network of proxies: an address and how many of its leading bits count.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Network {
    address: IpAddr,
    prefix: u8,
}

impl Network {
    /// Reads `192.0.2.7`, `192.0.2.0/24`, `2001:db8::1` or `2001:db8::/32`.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let (address, prefix) = match text.split_once('/') {
            Some((address, prefix)) => (address, Some(prefix)),
            None => (text, None),
        };
        let address: IpAddr = address.parse().ok()?;
        let widest: u8 = if address.is_ipv4() { 32 } else { 128 };
        let prefix = match prefix {
            // No sign, no spaces and no leading zeros: one way to write each network.
            Some(text) => {
                let prefix: u8 = text.parse().ok()?;
                if prefix > widest || prefix.to_string() != text {
                    return None;
                }
                prefix
            }
            None => widest,
        };
        Some(Self { address, prefix })
    }

    /// Whether `candidate` is inside this network. An IPv4 address is never inside an IPv6
    /// network, nor the other way around.
    #[must_use]
    pub fn contains(&self, candidate: IpAddr) -> bool {
        match (self.address, candidate) {
            (IpAddr::V4(network), IpAddr::V4(candidate)) => {
                let shift = 32u32.saturating_sub(u32::from(self.prefix));
                let mask = u32::MAX.checked_shl(shift).unwrap_or(0);
                (u32::from(network) & mask) == (u32::from(candidate) & mask)
            }
            (IpAddr::V6(network), IpAddr::V6(candidate)) => {
                let shift = 128u32.saturating_sub(u32::from(self.prefix));
                let mask = u128::MAX.checked_shl(shift).unwrap_or(0);
                (u128::from(network) & mask) == (u128::from(candidate) & mask)
            }
            _ => false,
        }
    }
}

/// Where the address of a connector comes from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClientIpSource {
    /// The address of the socket: nothing sits between the connectors and the hub.
    Socket,
    /// The forwarding header, believed only when the socket is one of these proxies.
    Forwarded {
        /// The proxies whose word is taken. Never empty.
        trusted_proxies: Vec<Network>,
    },
}

/// What `serve` needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServeConfig {
    /// The database and the data folder.
    pub storage: StorageConfig,
    /// The address of the port of the connectors.
    pub listen: SocketAddr,
    /// The address of the internal port.
    pub listen_internal: SocketAddr,
    /// The address that goes in the block.
    pub public_url: PublicUrl,
    /// Where the address of a connector comes from. There is no default: a wrong guess
    /// either lets anyone forge the address or shows the proxy as every connector.
    pub client_ip: ClientIpSource,
    /// The panel of the admin. `None`, the default: the hub listens on no port for it
    /// (`docs/decisoes/0028-painel-fechado-por-padrao.md`).
    pub panel: Option<PanelConfig>,
    /// The engine that the installation brings (a third service of the composition). `None`,
    /// the default: every engine is the admin's, set in the panel.
    pub installation_engine: Option<InstallationEngineConfig>,
    /// The port Meta's webhook calls (the official engine). `None`, the default: the hub
    /// listens on no port for it.
    pub webhook: Option<WebhookConfig>,
    /// The port the agents of other platforms reach (OAuth and MCP). `None`, the default: the
    /// hub listens on no port for them.
    pub agents: Option<AgentsConfig>,
}

/// Where the port of the agents of other platforms listens and at which address they reach it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentsConfig {
    /// The address of the port: never the one of another port.
    pub listen: SocketAddr,
    /// The address the agents reach, `https://` and only the name.
    pub url: PublicUrl,
}

/// Where the port of Meta's webhook listens and at which address Meta reaches it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebhookConfig {
    /// The address of the port: never the one of another port.
    pub listen: SocketAddr,
    /// The address Meta calls, `https://` and only the name: the guided setup shows it with the
    /// path of the engine to paste into Meta.
    pub url: PublicUrl,
}

impl WebhookConfig {
    /// Reads `ARAUTO_WEBHOOK_URL` alone: what the admin command needs to show the address.
    /// `Ok(None)` when it is not set.
    ///
    /// # Errors
    /// [`ConfigError`] when it is set and is not such an address.
    pub fn read_url(env: &impl Lookup) -> Result<Option<PublicUrl>, ConfigError> {
        let Some(text) = value(env, names::WEBHOOK_URL) else {
            return Ok(None);
        };
        webhook_url(&text).map(Some).map_err(|what| ConfigError {
            problems: vec![Problem {
                variable: names::WEBHOOK_URL,
                what,
            }],
        })
    }
}

/// The address Meta calls: `https://` only (Meta calls no other), with no path.
fn webhook_url(text: &str) -> Result<PublicUrl, String> {
    match PublicUrl::parse(text) {
        Ok(url) if url.is_secure() => Ok(url),
        Ok(_) => Err("is not usable: Meta calls only an https:// address".to_owned()),
        Err(rule) => Err(format!("is not usable: {rule}")),
    }
}

/// The engine that the installation brings: all three variables are set, by whoever controls
/// the composition, or none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstallationEngineConfig {
    /// Where the hub reaches the engine.
    pub address: EngineAddress,
    /// Where the engine reaches the internal port of the hub.
    pub events_url: EventsUrl,
    /// The folder where the hub writes the digest of the engine key. Absolute, and never the
    /// data folder, inside it or around it.
    pub digest_dir: PathBuf,
}

/// Where the panel of the admin listens and at which address the browser reaches it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PanelConfig {
    /// The address of the port of the panel: never the one of the connectors.
    pub listen: SocketAddr,
    /// The address the admin types in the browser. The `Host` and the `Origin` of every
    /// request are checked against it, and the cookie of the session follows its scheme.
    pub url: PublicUrl,
}

impl ServeConfig {
    /// Reads every variable of the hub.
    ///
    /// # Errors
    /// [`ConfigError`] with every variable that is missing or wrong.
    pub fn read(env: &impl Lookup) -> Result<Self, ConfigError> {
        let mut problems = Vec::new();
        let storage = read_storage(env, &mut problems);
        let listen = read_listen(
            env,
            names::LISTEN,
            "the port of the connectors",
            &mut problems,
        );
        let listen_internal = read_listen(
            env,
            names::LISTEN_INTERNAL,
            "the internal port",
            &mut problems,
        );
        if let (Some(listen), Some(internal)) = (listen, listen_internal)
            && listen == internal
        {
            problems.push(Problem {
                variable: names::LISTEN_INTERNAL,
                what: format!(
                    "is the same address as {}; the internal port is another one, and is \
                     never published",
                    names::LISTEN
                ),
            });
        }
        let public_url = read_public_url(env, &mut problems);
        let client_ip = read_client_ip(env, &mut problems);
        let panel = read_panel(env, listen, listen_internal, &mut problems);
        let installation_engine = read_installation_engine(
            env,
            storage.as_ref().map(|storage| storage.data_dir.as_path()),
            &mut problems,
        );
        let panel_listen = panel
            .as_ref()
            .and_then(|panel| panel.as_ref().map(|p| p.listen));
        let webhook = read_webhook(
            env,
            [
                (listen, names::LISTEN),
                (listen_internal, names::LISTEN_INTERNAL),
                (panel_listen, names::LISTEN_PANEL),
            ],
            &mut problems,
        );
        let webhook_listen = webhook
            .as_ref()
            .and_then(|webhook| webhook.as_ref().map(|webhook| webhook.listen));
        let agents = read_agents(
            env,
            [
                (listen, names::LISTEN),
                (listen_internal, names::LISTEN_INTERNAL),
                (panel_listen, names::LISTEN_PANEL),
                (webhook_listen, names::LISTEN_WEBHOOK),
            ],
            panel.as_ref().is_some_and(Option::is_some),
            &mut problems,
        );
        let config = match (
            storage,
            listen,
            listen_internal,
            public_url,
            client_ip,
            panel,
            installation_engine,
            webhook,
            agents,
        ) {
            (
                Some(storage),
                Some(listen),
                Some(listen_internal),
                Some(public_url),
                Some(client_ip),
                Some(panel),
                Some(installation_engine),
                Some(webhook),
                Some(agents),
            ) => Some(Self {
                storage,
                listen,
                listen_internal,
                public_url,
                client_ip,
                panel,
                installation_engine,
                webhook,
                agents,
            }),
            _ => None,
        };
        finish(config, problems)
    }
}

/// The engine of the installation: off when none of its three variables is set
/// (`Some(None)`), on when all three are and are right (`Some(Some(..))`), and a problem
/// otherwise (`None`). A problem names the variable and the rule, never the value.
fn read_installation_engine(
    env: &impl Lookup,
    data_dir: Option<&Path>,
    problems: &mut Vec<Problem>,
) -> Option<Option<InstallationEngineConfig>> {
    let url = value(env, names::ENGINE_URL);
    let events = value(env, names::ENGINE_EVENTS_URL);
    let dir = value(env, names::ENGINE_DIGEST_DIR);
    if url.is_none() && events.is_none() && dir.is_none() {
        return Some(None);
    }
    let mut complete = true;
    for (set, variable) in [
        (url.is_some(), names::ENGINE_URL),
        (events.is_some(), names::ENGINE_EVENTS_URL),
        (dir.is_some(), names::ENGINE_DIGEST_DIR),
    ] {
        if !set {
            complete = false;
            problems.push(Problem {
                variable,
                what: format!(
                    "is not set; {}, {} and {} are set together, by the recipe that brings \
                     the engine",
                    names::ENGINE_URL,
                    names::ENGINE_EVENTS_URL,
                    names::ENGINE_DIGEST_DIR
                ),
            });
        }
    }
    if !complete {
        return None;
    }
    let address = match EngineAddress::parse(&url?) {
        Ok(address) => Some(address),
        Err(rule) => {
            problems.push(Problem {
                variable: names::ENGINE_URL,
                what: format!("is not usable: {rule}"),
            });
            None
        }
    };
    let events_url = match EventsUrl::parse(&events?) {
        Ok(address) => Some(address),
        Err(rule) => {
            problems.push(Problem {
                variable: names::ENGINE_EVENTS_URL,
                what: format!("is not usable: {rule}"),
            });
            None
        }
    };
    let digest_dir = match check_digest_dir(&dir?, data_dir) {
        Ok(path) => Some(path),
        Err(what) => {
            problems.push(Problem {
                variable: names::ENGINE_DIGEST_DIR,
                what: what.to_owned(),
            });
            None
        }
    };
    Some(Some(InstallationEngineConfig {
        address: address?,
        events_url: events_url?,
        digest_dir: digest_dir?,
    }))
}

/// The folder of the digest: absolute, short, with no `..`, and apart from the data folder,
/// which holds the master key (compared by path components, with a relative data folder made
/// absolute first; a link is not followed). The text of a problem is fixed.
fn check_digest_dir(text: &str, data_dir: Option<&Path>) -> Result<PathBuf, &'static str> {
    if text.trim() != text {
        return Err("must not start or end with a space");
    }
    let path = PathBuf::from(text);
    if !is_absolute_text(&path, text) {
        return Err("must be an absolute folder");
    }
    if text.len() > ENGINE_DIGEST_DIR_MAX_LEN {
        return Err("is too long: at most 255 bytes");
    }
    if path.components().any(|part| part == Component::ParentDir) {
        return Err("must not have a `..` part");
    }
    if let Some(data_dir) = data_dir {
        let data_dir = if is_absolute_text(data_dir, &data_dir.to_string_lossy()) {
            data_dir.to_path_buf()
        } else {
            std::path::absolute(data_dir).map_err(
                |_| "cannot be checked against ARAUTO_DATA_DIR, which is a relative folder",
            )?
        };
        if path.starts_with(&data_dir) || data_dir.starts_with(&path) {
            return Err(
                "must be a folder apart from ARAUTO_DATA_DIR: the engine reads it, and the \
                 data folder holds the master key",
            );
        }
    }
    Ok(path)
}

/// Whether a folder is absolute. In the tests a leading slash counts everywhere, because the
/// hub runs on Linux and the tests also run on Windows; the build for production never does.
fn is_absolute_text(path: &Path, text: &str) -> bool {
    path.is_absolute() || (cfg!(test) && text.starts_with('/'))
}

fn finish<T>(value: Option<T>, problems: Vec<Problem>) -> Result<T, ConfigError> {
    match value {
        Some(value) if problems.is_empty() => Ok(value),
        _ => Err(ConfigError { problems }),
    }
}

/// The value of a variable, with an empty one counted as not set.
fn value(env: &impl Lookup, variable: &str) -> Option<String> {
    env.get(variable).filter(|text| !text.trim().is_empty())
}

fn missing(variable: &'static str, what_for: &str, example: &str) -> Problem {
    Problem {
        variable,
        what: format!("is not set; it is {what_for}, like {example}"),
    }
}

fn read_storage(env: &impl Lookup, problems: &mut Vec<Problem>) -> Option<StorageConfig> {
    let database_url = match value(env, names::DATABASE_URL) {
        Some(url) if url.starts_with("postgres://") || url.starts_with("postgresql://") => {
            Some(DatabaseUrl(url))
        }
        // The value is not shown: it may carry a password.
        Some(_) => {
            problems.push(Problem {
                variable: names::DATABASE_URL,
                what: "is not a PostgreSQL address; it starts with postgres://".to_owned(),
            });
            None
        }
        None => {
            problems.push(missing(
                names::DATABASE_URL,
                "the PostgreSQL database of the hub",
                "postgres://arauto@127.0.0.1:5432/arauto",
            ));
            None
        }
    };
    let data_dir = match value(env, names::DATA_DIR) {
        Some(dir) => Some(PathBuf::from(dir)),
        None => {
            problems.push(missing(
                names::DATA_DIR,
                "the folder of the master key and of the audit mark, outside the volume of \
                 the database",
                "/var/lib/arauto",
            ));
            None
        }
    };
    let allow_unsafe_db = match value(env, names::ALLOW_UNSAFE_DB).as_deref() {
        None => Some(false),
        Some("1") => Some(true),
        Some(_) => {
            problems.push(Problem {
                variable: names::ALLOW_UNSAFE_DB,
                what: "is either not set or 1; it is a test option that lets the hub start on \
                       a database that does not force its writes to disk"
                    .to_owned(),
            });
            None
        }
    };
    // The value is not repeated: whoever mistakes this variable for the password itself would
    // see it printed.
    let password_rotation = match value(env, names::DATABASE_PASSWORD).as_deref() {
        None => Some(PasswordRotation::Never),
        Some(PasswordRotation::AT_FIRST_ACCESS) => Some(PasswordRotation::AtFirstAccess),
        Some(_) => {
            problems.push(Problem {
                variable: names::DATABASE_PASSWORD,
                what: format!(
                    "is either not set or {}; it is not the password: it says whether the hub \
                     replaces the password of its database role, once, right after the first \
                     passkey of the panel",
                    PasswordRotation::AT_FIRST_ACCESS
                ),
            });
            None
        }
    };
    Some(StorageConfig {
        database_url: database_url?,
        data_dir: data_dir?,
        allow_unsafe_db: allow_unsafe_db?,
        password_rotation: password_rotation?,
    })
}

fn read_listen(
    env: &impl Lookup,
    variable: &'static str,
    what_for: &str,
    problems: &mut Vec<Problem>,
) -> Option<SocketAddr> {
    let Some(text) = value(env, variable) else {
        problems.push(missing(
            variable,
            &format!("the address {what_for} listens on"),
            "127.0.0.1:8443",
        ));
        return None;
    };
    match text.parse::<SocketAddr>() {
        Ok(address) if address.port() != 0 => Some(address),
        _ => {
            problems.push(Problem {
                variable,
                what: "is not an address with a port, like 127.0.0.1:8443 or [::]:8443".to_owned(),
            });
            None
        }
    }
}

/// The panel: off when neither of its variables is set (`Some(None)`), on when both are and
/// are right (`Some(Some(..))`), and a problem otherwise (`None`).
fn read_panel(
    env: &impl Lookup,
    listen: Option<SocketAddr>,
    listen_internal: Option<SocketAddr>,
    problems: &mut Vec<Problem>,
) -> Option<Option<PanelConfig>> {
    let address = value(env, names::LISTEN_PANEL);
    let url = value(env, names::PANEL_URL);
    let (address, url) = match (address, url) {
        (None, None) => return Some(None),
        (Some(_), None) => {
            problems.push(Problem {
                variable: names::PANEL_URL,
                what: format!(
                    "is not set, and {} is; it is the address the admin opens the panel at, \
                     like https://panel.example.com or, through a tunnel, http://localhost:8445",
                    names::LISTEN_PANEL
                ),
            });
            return None;
        }
        (None, Some(_)) => {
            problems.push(Problem {
                variable: names::LISTEN_PANEL,
                what: format!(
                    "is not set, and {} is; it is the address the port of the panel listens \
                     on, like 127.0.0.1:8445",
                    names::PANEL_URL
                ),
            });
            return None;
        }
        (Some(address), Some(url)) => (address, url),
    };
    let address = match address.parse::<SocketAddr>() {
        Ok(address) if address.port() != 0 => Some(address),
        _ => {
            problems.push(Problem {
                variable: names::LISTEN_PANEL,
                what: "is not an address with a port, like 127.0.0.1:8445 or [::]:8445".to_owned(),
            });
            None
        }
    };
    // The login of the admin never travels to the port of the connectors, nor to the one
    // the engine reaches (docs/03-arquitetura.md, section 4).
    if let Some(address) = address {
        for (other, name) in [
            (listen, names::LISTEN),
            (listen_internal, names::LISTEN_INTERNAL),
        ] {
            if other == Some(address) {
                problems.push(Problem {
                    variable: names::LISTEN_PANEL,
                    what: format!("is the same address as {name}; the panel has a port of its own"),
                });
                return None;
            }
        }
    }
    let url = match PublicUrl::parse(&url) {
        Ok(url) => Some(url),
        Err(rule) => {
            problems.push(Problem {
                variable: names::PANEL_URL,
                what: format!("is not usable: {rule}"),
            });
            None
        }
    };
    Some(Some(PanelConfig {
        listen: address?,
        url: url?,
    }))
}

/// The port of Meta's webhook: on when both of its variables are set and right
/// (`Some(Some(..))`), and a problem when one is wrong or the address Meta calls has no port
/// (`None`). It is **off** (`Some(None)`) when the address Meta calls is not set, even with the
/// port named: a recipe names the port, as it does for the panel, and the port opens only once
/// the admin gives the address of its domain. Its address is none of the other ports': Meta's
/// calls never reach the connectors, the engine or the panel.
fn read_webhook(
    env: &impl Lookup,
    others: [(Option<SocketAddr>, &'static str); 3],
    problems: &mut Vec<Problem>,
) -> Option<Option<WebhookConfig>> {
    let address = value(env, names::LISTEN_WEBHOOK);
    let url = value(env, names::WEBHOOK_URL);
    let (address, url) = match (address, url) {
        (_, None) => return Some(None),
        (None, Some(_)) => {
            problems.push(Problem {
                variable: names::LISTEN_WEBHOOK,
                what: format!(
                    "is not set, and {} is; it is the address the port of Meta's webhook \
                     listens on, like 0.0.0.0:8446",
                    names::WEBHOOK_URL
                ),
            });
            return None;
        }
        (Some(address), Some(url)) => (address, url),
    };
    let address = match address.parse::<SocketAddr>() {
        Ok(address) if address.port() != 0 => Some(address),
        _ => {
            problems.push(Problem {
                variable: names::LISTEN_WEBHOOK,
                what: "is not an address with a port, like 0.0.0.0:8446 or [::]:8446".to_owned(),
            });
            None
        }
    };
    if let Some(address) = address {
        for (other, name) in others {
            if other == Some(address) {
                problems.push(Problem {
                    variable: names::LISTEN_WEBHOOK,
                    what: format!(
                        "is the same address as {name}; Meta's webhook has a port of its own"
                    ),
                });
                return None;
            }
        }
    }
    let url = match webhook_url(&url) {
        Ok(url) => Some(url),
        Err(what) => {
            problems.push(Problem {
                variable: names::WEBHOOK_URL,
                what,
            });
            None
        }
    };
    Some(Some(WebhookConfig {
        listen: address?,
        url: url?,
    }))
}

/// The port of the agents of other platforms: on when both of its variables are set and right
/// (`Some(Some(..))`), off (`Some(None)`) when the address they reach is not set, and a
/// problem (`None`) when one is wrong, the panel is off or the address is one of another port's.
fn read_agents(
    env: &impl Lookup,
    others: [(Option<SocketAddr>, &'static str); 4],
    has_panel: bool,
    problems: &mut Vec<Problem>,
) -> Option<Option<AgentsConfig>> {
    let address = value(env, names::LISTEN_AGENTS);
    let url = value(env, names::AGENTS_URL);
    let (address, url) = match (address, url) {
        (_, None) => return Some(None),
        (None, Some(_)) => {
            problems.push(Problem {
                variable: names::LISTEN_AGENTS,
                what: format!(
                    "is not set, and {} is; it is the address the port of the agents of other \
                     platforms listens on, like 0.0.0.0:8447",
                    names::AGENTS_URL
                ),
            });
            return None;
        }
        (Some(address), Some(url)) => (address, url),
    };
    if !has_panel {
        problems.push(Problem {
            variable: names::LISTEN_AGENTS,
            what: "needs the panel: the admin approves each sign-in there.".to_owned(),
        });
        return None;
    }
    let address = match address.parse::<SocketAddr>() {
        Ok(address) if address.port() != 0 => Some(address),
        _ => {
            problems.push(Problem {
                variable: names::LISTEN_AGENTS,
                what: "is not an address with a port, like 0.0.0.0:8447 or [::]:8447".to_owned(),
            });
            None
        }
    };
    if let Some(address) = address {
        for (other, name) in others {
            if other == Some(address) {
                problems.push(Problem {
                    variable: names::LISTEN_AGENTS,
                    what: format!(
                        "is the same address as {name}; the agents of other platforms have a \
                         port of their own"
                    ),
                });
                return None;
            }
        }
    }
    let url = match PublicUrl::parse(&url) {
        Ok(url) if url.is_secure() => Some(url),
        Ok(_) => {
            problems.push(Problem {
                variable: names::AGENTS_URL,
                what: "is not usable: the agents of other platforms reach only an https:// address"
                    .to_owned(),
            });
            None
        }
        Err(rule) => {
            problems.push(Problem {
                variable: names::AGENTS_URL,
                what: format!("is not usable: {rule}"),
            });
            None
        }
    };
    Some(Some(AgentsConfig {
        listen: address?,
        url: url?,
    }))
}

fn read_public_url(env: &impl Lookup, problems: &mut Vec<Problem>) -> Option<PublicUrl> {
    let Some(text) = value(env, names::PUBLIC_URL) else {
        problems.push(missing(
            names::PUBLIC_URL,
            "the address of the hub that goes in the block",
            "https://hub.example.com",
        ));
        return None;
    };
    match PublicUrl::parse(&text) {
        Ok(url) => Some(url),
        Err(rule) => {
            problems.push(Problem {
                variable: names::PUBLIC_URL,
                what: format!("is not usable: {rule}"),
            });
            None
        }
    }
}

fn read_client_ip(env: &impl Lookup, problems: &mut Vec<Problem>) -> Option<ClientIpSource> {
    let proxies = value(env, names::TRUSTED_PROXIES);
    let Some(source) = value(env, names::CLIENT_IP_SOURCE) else {
        problems.push(Problem {
            variable: names::CLIENT_IP_SOURCE,
            what: "is not set; it is `socket` when the connectors reach the hub directly, or \
                   `forwarded` when a proxy sits in front of it (then ARAUTO_TRUSTED_PROXIES \
                   lists the proxies)"
                .to_owned(),
        });
        return None;
    };
    match source.as_str() {
        "socket" => {
            if proxies.is_some() {
                problems.push(Problem {
                    variable: names::TRUSTED_PROXIES,
                    what: "is set, but ARAUTO_CLIENT_IP_SOURCE is `socket`, which trusts no \
                           proxy; unset it, or use `forwarded`"
                        .to_owned(),
                });
                return None;
            }
            Some(ClientIpSource::Socket)
        }
        "forwarded" => {
            let Some(list) = proxies else {
                problems.push(Problem {
                    variable: names::TRUSTED_PROXIES,
                    what: "is not set, and ARAUTO_CLIENT_IP_SOURCE is `forwarded`; it lists \
                           the proxies in front of the hub, like 192.0.2.10,198.51.100.0/24"
                        .to_owned(),
                });
                return None;
            };
            let items: Vec<&str> = list.split(',').map(str::trim).collect();
            let networks: Option<Vec<Network>> =
                items.iter().map(|item| Network::parse(item)).collect();
            match networks {
                Some(networks) if networks.len() <= TRUSTED_PROXIES_MAX => {
                    Some(ClientIpSource::Forwarded {
                        trusted_proxies: networks,
                    })
                }
                _ => {
                    problems.push(Problem {
                        variable: names::TRUSTED_PROXIES,
                        what: format!(
                            "is not a list of up to {TRUSTED_PROXIES_MAX} addresses or \
                             networks separated by commas, like 192.0.2.10,198.51.100.0/24"
                        ),
                    });
                    None
                }
            }
        }
        _ => {
            problems.push(Problem {
                variable: names::CLIENT_IP_SOURCE,
                what: "is either `socket` or `forwarded`".to_owned(),
            });
            None
        }
    }
}

/// Splits `host:port`. An IPv6 address comes in brackets, so its colons are not the port.
fn split_port(authority: &str) -> (&str, Option<&str>) {
    if authority.starts_with('[') {
        return match authority.split_once("]:") {
            Some((host, port)) => (&authority[..=host.len()], Some(port)),
            None => (authority, None),
        };
    }
    match authority.rsplit_once(':') {
        Some((host, port)) => (host, Some(port)),
        None => (authority, None),
    }
}

/// A DNS name, an IPv4 address, or an IPv6 address in brackets.
fn is_host(host: &str) -> bool {
    if let Some(inner) = host.strip_prefix('[') {
        return inner
            .strip_suffix(']')
            .is_some_and(|address| address.parse::<std::net::Ipv6Addr>().is_ok());
    }
    !host.is_empty()
        && host.split('.').all(|label| {
            !label.is_empty()
                && label.len() <= 63
                && !label.starts_with('-')
                && !label.ends_with('-')
                && label
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
        })
}

fn is_this_machine(host: &str) -> bool {
    host.eq_ignore_ascii_case("localhost") || host == "127.0.0.1" || host == "[::1]"
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn env(pairs: &[(&str, &str)]) -> impl Lookup {
        let map: HashMap<String, String> = pairs
            .iter()
            .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
            .collect();
        move |name: &str| map.get(name).cloned()
    }

    const FULL: [(&str, &str); 7] = [
        (
            names::DATABASE_URL,
            "postgres://arauto:s3cr3t-pass@db.example.com/arauto",
        ),
        (names::DATA_DIR, "/var/lib/arauto"),
        (names::LISTEN, "0.0.0.0:8443"),
        (names::LISTEN_INTERNAL, "127.0.0.1:9000"),
        (names::PUBLIC_URL, "https://hub.example.com"),
        (names::CLIENT_IP_SOURCE, "forwarded"),
        (
            names::TRUSTED_PROXIES,
            "192.0.2.10, 198.51.100.0/24,2001:db8::/32",
        ),
    ];

    fn without(variable: &str) -> Vec<(&'static str, &'static str)> {
        FULL.iter()
            .copied()
            .filter(|(name, _)| *name != variable)
            .collect()
    }

    fn with(variable: &'static str, value: &'static str) -> Vec<(&'static str, &'static str)> {
        let mut pairs = without(variable);
        pairs.push((variable, value));
        pairs
    }

    fn variables(error: &ConfigError) -> Vec<&'static str> {
        error.problems.iter().map(|p| p.variable).collect()
    }

    #[test]
    fn the_hub_reads_every_variable() {
        let config = ServeConfig::read(&env(&FULL)).unwrap();
        assert_eq!(
            config.storage.database_url.expose(),
            "postgres://arauto:s3cr3t-pass@db.example.com/arauto"
        );
        assert_eq!(config.storage.data_dir, PathBuf::from("/var/lib/arauto"));
        assert!(!config.storage.allow_unsafe_db);
        assert_eq!(config.listen, "0.0.0.0:8443".parse().unwrap());
        assert_eq!(config.listen_internal, "127.0.0.1:9000".parse().unwrap());
        assert_eq!(
            config.public_url.channel_url(),
            "wss://hub.example.com/v1/channel"
        );
        let ClientIpSource::Forwarded { trusted_proxies } = config.client_ip else {
            panic!("forwarded was asked for");
        };
        assert_eq!(trusted_proxies.len(), 3);
        // The panel is closed by default: with no variable of its own, no port.
        assert_eq!(config.panel, None);
    }

    #[test]
    fn the_panel_is_off_until_both_of_its_variables_are_set_and_right() {
        let mut pairs = FULL.to_vec();
        pairs.push((names::LISTEN_PANEL, "127.0.0.1:8445"));
        pairs.push((names::PANEL_URL, "http://localhost:8445"));
        let panel = ServeConfig::read(&env(&pairs)).unwrap().panel.unwrap();
        assert_eq!(panel.listen, "127.0.0.1:8445".parse().unwrap());
        assert_eq!(panel.url.origin(), "http://localhost:8445");
        assert_eq!(panel.url.authority(), "localhost:8445");
        assert!(!panel.url.is_secure());

        // One without the other is a mistake, said on the one that is missing.
        let mut only_port = FULL.to_vec();
        only_port.push((names::LISTEN_PANEL, "127.0.0.1:8445"));
        let error = ServeConfig::read(&env(&only_port)).unwrap_err();
        assert_eq!(variables(&error), [names::PANEL_URL]);
        let mut only_url = FULL.to_vec();
        only_url.push((names::PANEL_URL, "https://panel.example.com"));
        let error = ServeConfig::read(&env(&only_url)).unwrap_err();
        assert_eq!(variables(&error), [names::LISTEN_PANEL]);

        // The panel never shares a port: the login of the admin does not travel to the port
        // of the connectors, nor to the one the engine reaches.
        for taken in ["0.0.0.0:8443", "127.0.0.1:9000"] {
            let mut pairs = FULL.to_vec();
            pairs.push((names::LISTEN_PANEL, taken));
            pairs.push((names::PANEL_URL, "https://panel.example.com"));
            let error = ServeConfig::read(&env(&pairs)).unwrap_err();
            assert_eq!(variables(&error), [names::LISTEN_PANEL], "{taken}");
        }

        // The address of the panel follows the rules of the public address: https, or http
        // on this machine only, and nothing after the host.
        for bad in [
            "http://panel.example.com",
            "panel.example.com",
            "https://panel.example.com/admin",
        ] {
            let mut pairs = FULL.to_vec();
            pairs.push((names::LISTEN_PANEL, "127.0.0.1:8445"));
            pairs.push((names::PANEL_URL, bad));
            let error = ServeConfig::read(&env(&pairs)).unwrap_err();
            assert_eq!(variables(&error), [names::PANEL_URL], "{bad}");
        }
        for bad in ["8445", "localhost:8445", "0.0.0.0:0"] {
            let mut pairs = FULL.to_vec();
            pairs.push((names::LISTEN_PANEL, bad));
            pairs.push((names::PANEL_URL, "https://panel.example.com"));
            let error = ServeConfig::read(&env(&pairs)).unwrap_err();
            assert_eq!(variables(&error), [names::LISTEN_PANEL], "{bad}");
        }
    }

    #[test]
    fn each_command_asks_only_for_what_it_uses() {
        // `init`, `migrate` and `admin` run with the database and the data folder alone.
        let storage = [
            (
                names::DATABASE_URL,
                "postgres://arauto@127.0.0.1:5432/arauto",
            ),
            (names::DATA_DIR, "data"),
        ];
        let config = StorageConfig::read(&env(&storage)).unwrap();
        assert_eq!(config.data_dir, PathBuf::from("data"));

        // The block needs the public address and nothing else.
        let block = [(names::PUBLIC_URL, "https://hub.example.com")];
        assert!(PublicUrl::read(&env(&block)).is_ok());
        assert!(StorageConfig::read(&env(&block)).is_err());

        // And the hub needs all of it.
        let error = ServeConfig::read(&env(&storage)).unwrap_err();
        assert_eq!(
            variables(&error),
            [
                names::LISTEN,
                names::LISTEN_INTERNAL,
                names::PUBLIC_URL,
                names::CLIENT_IP_SOURCE
            ]
        );
    }

    #[test]
    fn everything_missing_is_said_at_once_and_by_name() {
        let error = ServeConfig::read(&env(&[])).unwrap_err();
        assert_eq!(
            variables(&error),
            [
                names::DATABASE_URL,
                names::DATA_DIR,
                names::LISTEN,
                names::LISTEN_INTERNAL,
                names::PUBLIC_URL,
                names::CLIENT_IP_SOURCE
            ]
        );
        let text = error.to_string();
        for variable in variables(&error) {
            assert!(text.contains(variable), "{variable} in {text}");
        }
        assert!(text.contains("is not set"), "{text}");

        let error = StorageConfig::read(&env(&[])).unwrap_err();
        assert_eq!(variables(&error), [names::DATABASE_URL, names::DATA_DIR]);
    }

    #[test]
    fn an_empty_variable_counts_as_not_set() {
        let error = ServeConfig::read(&env(&with(names::DATA_DIR, "  "))).unwrap_err();
        assert_eq!(variables(&error), [names::DATA_DIR]);
        assert!(error.to_string().contains("is not set"));
    }

    #[test]
    fn the_client_ip_source_has_no_default() {
        let mut pairs = without(names::CLIENT_IP_SOURCE);
        pairs.retain(|(name, _)| *name != names::TRUSTED_PROXIES);
        let error = ServeConfig::read(&env(&pairs)).unwrap_err();
        assert_eq!(variables(&error), [names::CLIENT_IP_SOURCE]);

        let error =
            ServeConfig::read(&env(&with(names::CLIENT_IP_SOURCE, "x-real-ip"))).unwrap_err();
        assert_eq!(variables(&error), [names::CLIENT_IP_SOURCE]);
    }

    #[test]
    fn forwarded_needs_the_proxies_and_socket_refuses_them() {
        let error = ServeConfig::read(&env(&without(names::TRUSTED_PROXIES))).unwrap_err();
        assert_eq!(variables(&error), [names::TRUSTED_PROXIES]);

        let error = ServeConfig::read(&env(&with(names::CLIENT_IP_SOURCE, "socket"))).unwrap_err();
        assert_eq!(variables(&error), [names::TRUSTED_PROXIES]);

        let mut socket = with(names::CLIENT_IP_SOURCE, "socket");
        socket.retain(|(name, _)| *name != names::TRUSTED_PROXIES);
        let config = ServeConfig::read(&env(&socket)).unwrap();
        assert_eq!(config.client_ip, ClientIpSource::Socket);

        for list in [
            "",
            ",",
            "192.0.2.1,",
            "proxy.example.com",
            "192.0.2.0/33",
            "*",
        ] {
            let pairs: Vec<(&str, &str)> = without(names::TRUSTED_PROXIES)
                .into_iter()
                .chain([(names::TRUSTED_PROXIES, list)])
                .collect();
            let error = ServeConfig::read(&env(&pairs)).unwrap_err();
            assert_eq!(variables(&error), [names::TRUSTED_PROXIES], "{list:?}");
        }
    }

    #[test]
    fn the_database_address_never_shows() {
        let secret = "s3cr3t-pass";
        let config = ServeConfig::read(&env(&FULL)).unwrap();
        assert!(!format!("{config:?}").contains(secret));
        assert!(!format!("{:?}", config.storage).contains(secret));
        assert_eq!(
            format!("{:?}", config.storage.database_url),
            "DatabaseUrl([redacted])"
        );

        // A wrong address is refused without being repeated.
        let wrong = with(
            names::DATABASE_URL,
            "mysql://root:s3cr3t-pass@db.example.com/x",
        );
        let error = ServeConfig::read(&env(&wrong)).unwrap_err();
        assert_eq!(variables(&error), [names::DATABASE_URL]);
        assert!(!error.to_string().contains(secret));
        assert!(!format!("{error:?}").contains(secret));
    }

    #[test]
    fn the_unsafe_database_option_is_explicit() {
        let on = with(names::ALLOW_UNSAFE_DB, "1");
        assert!(
            ServeConfig::read(&env(&on))
                .unwrap()
                .storage
                .allow_unsafe_db
        );
        for other in ["0", "true", "yes", "on", "2", " 1 x"] {
            let pairs: Vec<(&str, &str)> = FULL
                .iter()
                .copied()
                .chain([(names::ALLOW_UNSAFE_DB, other)])
                .collect();
            let error = ServeConfig::read(&env(&pairs)).unwrap_err();
            assert_eq!(variables(&error), [names::ALLOW_UNSAFE_DB], "{other:?}");
        }
    }

    #[test]
    fn the_hub_replaces_its_database_password_only_when_asked_with_the_exact_word() {
        assert_eq!(
            ServeConfig::read(&env(&FULL))
                .unwrap()
                .storage
                .password_rotation,
            PasswordRotation::Never
        );
        let on = with(names::DATABASE_PASSWORD, "rotate-at-first-access");
        assert_eq!(
            ServeConfig::read(&env(&on))
                .unwrap()
                .storage
                .password_rotation,
            PasswordRotation::AtFirstAccess
        );
        let blank = with(names::DATABASE_PASSWORD, " ");
        assert_eq!(
            ServeConfig::read(&env(&blank))
                .unwrap()
                .storage
                .password_rotation,
            PasswordRotation::Never
        );
        // Anything else is a mistake, said without repeating the value: it may be a password.
        for other in [
            "s3cr3t-database-pass",
            "rotate",
            "ROTATE-AT-FIRST-ACCESS",
            " rotate-at-first-access",
            "1",
            "never",
        ] {
            let pairs: Vec<(&str, &str)> = FULL
                .iter()
                .copied()
                .chain([(names::DATABASE_PASSWORD, other)])
                .collect();
            let error = ServeConfig::read(&env(&pairs)).unwrap_err();
            assert_eq!(variables(&error), [names::DATABASE_PASSWORD], "{other:?}");
            assert!(!error.to_string().contains("s3cr3t"), "{error}");
            assert!(!format!("{error:?}").contains("s3cr3t"), "{error:?}");
        }
        // Every command reads it: the admin command replaces the password too.
        let storage = [
            (
                names::DATABASE_URL,
                "postgres://arauto@127.0.0.1:5432/arauto",
            ),
            (names::DATA_DIR, "data"),
            (names::DATABASE_PASSWORD, "rotate-at-first-access"),
        ];
        assert_eq!(
            StorageConfig::read(&env(&storage))
                .unwrap()
                .password_rotation,
            PasswordRotation::AtFirstAccess
        );
    }

    #[test]
    fn the_database_is_reached_with_the_password_of_the_data_folder_when_it_has_one() {
        use sqlx::ConnectOptions;
        let dir = tempfile::tempdir().unwrap();
        let storage = StorageConfig {
            database_url: DatabaseUrl::new(
                "postgres://arauto:provisional@db.example.com/arauto".to_owned(),
            ),
            data_dir: dir.path().to_path_buf(),
            allow_unsafe_db: false,
            password_rotation: PasswordRotation::Never,
        };
        let password_of = |storage: &StorageConfig| {
            storage
                .database_target()
                .unwrap()
                .options()
                .to_url_lossy()
                .password()
                .map(str::to_owned)
        };
        assert_eq!(password_of(&storage).as_deref(), Some("provisional"));
        let kept = "0123456789abcdef".repeat(4);
        std::fs::write(dir.path().join("database.secret"), &kept).unwrap();
        assert_eq!(password_of(&storage).as_deref(), Some(kept.as_str()));
        // A damaged file stops the hub: it never falls back to the provisional password.
        std::fs::write(dir.path().join("database.secret"), "s3cr3t-but-damaged").unwrap();
        let error = storage.database_target().unwrap_err();
        assert!(error.to_string().contains("database.secret"), "{error}");
        assert!(!error.to_string().contains("s3cr3t-but-damaged"), "{error}");
    }

    #[test]
    fn the_listen_addresses_are_addresses_with_a_port_and_differ() {
        for wrong in [
            "8443",
            "localhost:8443",
            "0.0.0.0",
            "0.0.0.0:0",
            "0.0.0.0:99999",
        ] {
            let pairs: Vec<(&str, &str)> = without(names::LISTEN)
                .into_iter()
                .chain([(names::LISTEN, wrong)])
                .collect();
            let error = ServeConfig::read(&env(&pairs)).unwrap_err();
            assert_eq!(variables(&error), [names::LISTEN], "{wrong:?}");
        }
        let same = with(names::LISTEN_INTERNAL, "0.0.0.0:8443");
        let error = ServeConfig::read(&env(&same)).unwrap_err();
        assert_eq!(variables(&error), [names::LISTEN_INTERNAL]);
        let v6 = with(names::LISTEN, "[::]:8443");
        assert!(ServeConfig::read(&env(&v6)).is_ok());
    }

    #[test]
    fn the_public_address_is_a_host_over_tls() {
        let channel = |text: &str| PublicUrl::parse(text).map(|url| url.channel_url());
        assert_eq!(
            channel("https://hub.example.com").unwrap(),
            "wss://hub.example.com/v1/channel"
        );
        assert_eq!(
            channel("https://Hub.Example.com:8443/").unwrap(),
            "wss://hub.example.com:8443/v1/channel"
        );
        assert_eq!(
            channel("https://[2001:db8::1]:8443").unwrap(),
            "wss://[2001:db8::1]:8443/v1/channel"
        );
        assert_eq!(
            channel("http://127.0.0.1:8443").unwrap(),
            "ws://127.0.0.1:8443/v1/channel"
        );
        assert_eq!(
            channel("http://localhost:8443").unwrap(),
            "ws://localhost:8443/v1/channel"
        );
        assert_eq!(
            PublicUrl::parse("https://hub.example.com")
                .unwrap()
                .download_url("arauto-connector"),
            "https://hub.example.com/v1/download/arauto-connector"
        );

        let long = format!("https://{}.example.com", "a".repeat(300));
        for wrong in [
            "",
            "hub.example.com",
            "wss://hub.example.com",
            "ftp://hub.example.com",
            "https://",
            "https:///",
            "https://hub.example.com/path",
            "https://hub.example.com/?q=1",
            "https://hub.example.com#x",
            "https://user:pass@hub.example.com",
            "https://hub.example.com:0",
            "https://hub.example.com:port",
            "https://hub.example.com:65536",
            "https://hub..example.com",
            "https://-hub.example.com",
            "https://hub example.com",
            "https://h\u{00fc}b.example.com",
            "https://[not-an-address]",
            // Without TLS, only this machine.
            "http://hub.example.com",
            "http://192.0.2.1:8443",
            "http://127.0.0.1.example.com",
            long.as_str(),
        ] {
            assert!(PublicUrl::parse(wrong).is_err(), "{wrong:?}");
        }
    }

    #[test]
    fn a_network_contains_its_addresses_and_no_other() {
        let network = |text: &str| Network::parse(text).unwrap();
        let ip = |text: &str| text.parse::<IpAddr>().unwrap();

        assert!(network("192.0.2.7").contains(ip("192.0.2.7")));
        assert!(!network("192.0.2.7").contains(ip("192.0.2.8")));
        assert!(network("198.51.100.0/24").contains(ip("198.51.100.255")));
        assert!(!network("198.51.100.0/24").contains(ip("198.51.101.0")));
        assert!(network("198.51.100.77/24").contains(ip("198.51.100.1")));
        assert!(network("0.0.0.0/0").contains(ip("203.0.113.9")));
        assert!(!network("0.0.0.0/0").contains(ip("2001:db8::1")));
        assert!(network("2001:db8::/32").contains(ip("2001:db8:ffff::1")));
        assert!(!network("2001:db8::/32").contains(ip("2001:db9::1")));
        assert!(network("::/0").contains(ip("2001:db8::1")));
        assert!(!network("::/0").contains(ip("192.0.2.1")));
        assert!(network("2001:db8::1").contains(ip("2001:db8::1")));
        assert!(!network("2001:db8::1").contains(ip("2001:db8::2")));
        // An IPv4 address written as IPv6 is another address: no proxy is trusted by it.
        assert!(!network("192.0.2.0/24").contains(ip("::ffff:192.0.2.1")));

        for wrong in [
            "",
            "/",
            "192.0.2.0/",
            "192.0.2.0/33",
            "192.0.2.0/-1",
            "192.0.2.0/+8",
            "192.0.2.0/08",
            "192.0.2/24",
            "2001:db8::/129",
            "example.com",
            "192.0.2.0/24/8",
            " 192.0.2.1",
        ] {
            assert!(Network::parse(wrong).is_none(), "{wrong:?}");
        }
    }

    const ENGINE_URL_OK: &str = "http://engine:3000";
    const ENGINE_EVENTS_OK: &str = "http://hub:9000";
    const ENGINE_DIR_OK: &str = "/run/arauto-engine";

    fn engine_env(extra: &[(&'static str, &'static str)]) -> Vec<(&'static str, &'static str)> {
        let mut pairs: Vec<_> = FULL.to_vec();
        pairs.extend_from_slice(extra);
        pairs
    }

    fn all_three() -> [(&'static str, &'static str); 3] {
        [
            (names::ENGINE_URL, ENGINE_URL_OK),
            (names::ENGINE_EVENTS_URL, ENGINE_EVENTS_OK),
            (names::ENGINE_DIGEST_DIR, ENGINE_DIR_OK),
        ]
    }

    #[test]
    fn none_of_the_engine_variables_is_no_engine_of_the_installation() {
        let config = ServeConfig::read(&env(&FULL)).unwrap();
        assert_eq!(config.installation_engine, None);
    }

    #[test]
    fn all_three_engine_variables_make_the_engine_of_the_installation() {
        let config = ServeConfig::read(&env(&engine_env(&all_three()))).unwrap();
        let engine = config.installation_engine.unwrap();
        assert_eq!(engine.address.http().to_text(), "http://engine:3000");
        assert_eq!(engine.events_url.to_text(), "http://hub:9000");
        assert_eq!(engine.digest_dir, PathBuf::from(ENGINE_DIR_OK));
    }

    #[test]
    fn one_or_two_of_the_engine_variables_name_each_one_that_is_missing() {
        let three = all_three();
        for set in [[0], [1], [2]] {
            let pairs: Vec<_> = set.iter().map(|&i| three[i]).collect();
            let error = ServeConfig::read(&env(&engine_env(&pairs))).unwrap_err();
            let expected: Vec<_> = (0..3)
                .filter(|i| !set.contains(i))
                .map(|i| three[i].0)
                .collect();
            assert_eq!(variables(&error), expected);
        }
        for missing in 0..3 {
            let pairs: Vec<_> = (0..3).filter(|i| *i != missing).map(|i| three[i]).collect();
            let error = ServeConfig::read(&env(&engine_env(&pairs))).unwrap_err();
            assert_eq!(variables(&error), vec![three[missing].0]);
        }
    }

    #[test]
    fn an_empty_engine_variable_counts_as_not_set() {
        let pairs = engine_env(&[
            (names::ENGINE_URL, ""),
            (names::ENGINE_EVENTS_URL, "  "),
            (names::ENGINE_DIGEST_DIR, ""),
        ]);
        assert_eq!(
            ServeConfig::read(&env(&pairs)).unwrap().installation_engine,
            None
        );
        let pairs = engine_env(&[
            (names::ENGINE_URL, ENGINE_URL_OK),
            (names::ENGINE_EVENTS_URL, ENGINE_EVENTS_OK),
            (names::ENGINE_DIGEST_DIR, ""),
        ]);
        let error = ServeConfig::read(&env(&pairs)).unwrap_err();
        assert_eq!(variables(&error), vec![names::ENGINE_DIGEST_DIR]);
    }

    #[test]
    fn the_digest_folder_is_never_the_data_folder_nor_inside_it_nor_around_it() {
        for wrong in [
            "relative/dir",
            "run/arauto-engine",
            "/var/lib/arauto",
            "/var/lib/arauto/",
            "/var/lib/arauto/engine",
            "/var/lib",
            "/",
            "/run/../var/lib/arauto-engine",
            "/run/arauto-engine/..",
            "/run/arauto-engine ",
            " /run/arauto-engine",
        ] {
            let pairs = engine_env(&[
                (names::ENGINE_URL, ENGINE_URL_OK),
                (names::ENGINE_EVENTS_URL, ENGINE_EVENTS_OK),
                (names::ENGINE_DIGEST_DIR, wrong),
            ]);
            let error = ServeConfig::read(&env(&pairs)).unwrap_err();
            assert_eq!(
                variables(&error),
                vec![names::ENGINE_DIGEST_DIR],
                "{wrong:?}"
            );
        }
        // A sibling that only shares a prefix is another folder.
        let pairs = engine_env(&[
            (names::ENGINE_URL, ENGINE_URL_OK),
            (names::ENGINE_EVENTS_URL, ENGINE_EVENTS_OK),
            (names::ENGINE_DIGEST_DIR, "/var/lib/arauto-engine"),
        ]);
        assert!(ServeConfig::read(&env(&pairs)).is_ok());
    }

    #[test]
    fn a_relative_data_folder_is_compared_by_its_absolute_path() {
        let here = std::env::current_dir().unwrap();
        let leak = |path: PathBuf| -> &'static str {
            Box::leak(path.to_string_lossy().into_owned().into_boxed_str())
        };
        for wrong in [
            here.join("data"),
            here.join("data").join("engine"),
            here.clone(),
        ] {
            let wrong = leak(wrong);
            let pairs = engine_env(&[
                (names::DATA_DIR, "data"),
                (names::ENGINE_URL, ENGINE_URL_OK),
                (names::ENGINE_EVENTS_URL, ENGINE_EVENTS_OK),
                (names::ENGINE_DIGEST_DIR, wrong),
            ]);
            let error = ServeConfig::read(&env(&pairs)).unwrap_err();
            assert_eq!(
                variables(&error),
                vec![names::ENGINE_DIGEST_DIR],
                "{wrong:?}"
            );
        }
        // Another folder passes, and a sibling that only shares a prefix too.
        for right in [ENGINE_DIR_OK, leak(here.join("data-engine"))] {
            let pairs = engine_env(&[
                (names::DATA_DIR, "data"),
                (names::ENGINE_URL, ENGINE_URL_OK),
                (names::ENGINE_EVENTS_URL, ENGINE_EVENTS_OK),
                (names::ENGINE_DIGEST_DIR, right),
            ]);
            assert!(ServeConfig::read(&env(&pairs)).is_ok(), "{right:?}");
        }
    }

    #[test]
    fn a_digest_folder_longer_than_255_bytes_is_refused() {
        let long: &'static str = Box::leak(format!("/{}", "a".repeat(255)).into_boxed_str());
        let pairs = engine_env(&[
            (names::ENGINE_URL, ENGINE_URL_OK),
            (names::ENGINE_EVENTS_URL, ENGINE_EVENTS_OK),
            (names::ENGINE_DIGEST_DIR, long),
        ]);
        let error = ServeConfig::read(&env(&pairs)).unwrap_err();
        assert_eq!(variables(&error), vec![names::ENGINE_DIGEST_DIR]);
    }

    #[test]
    fn a_wrong_engine_address_is_a_problem_of_its_own_variable() {
        let pairs = engine_env(&[
            (names::ENGINE_URL, "http://engine_one:3000"),
            (names::ENGINE_EVENTS_URL, "ftp://hub:9000"),
            (names::ENGINE_DIGEST_DIR, ENGINE_DIR_OK),
        ]);
        let error = ServeConfig::read(&env(&pairs)).unwrap_err();
        assert_eq!(
            variables(&error),
            vec![names::ENGINE_URL, names::ENGINE_EVENTS_URL]
        );
    }

    #[test]
    fn a_problem_of_the_engine_variables_never_holds_the_value() {
        const MARK: &str = "zz-canary-value";
        let pairs = engine_env(&[
            (names::ENGINE_URL, "http://engine_zz-canary-value:3000/path"),
            (names::ENGINE_EVENTS_URL, "http://zz-canary-value@hub:9000"),
            (
                names::ENGINE_DIGEST_DIR,
                "zz-canary-value/../var/lib/arauto",
            ),
        ]);
        let error = ServeConfig::read(&env(&pairs)).unwrap_err();
        assert_eq!(error.problems.len(), 3);
        assert!(!error.to_string().contains(MARK), "{error}");
        let data = engine_env(&[
            (names::ENGINE_URL, ENGINE_URL_OK),
            (names::ENGINE_EVENTS_URL, ENGINE_EVENTS_OK),
            (names::ENGINE_DIGEST_DIR, "/var/lib/arauto/zz-canary-value"),
        ]);
        let error = ServeConfig::read(&env(&data)).unwrap_err();
        assert_eq!(error.problems.len(), 1);
        assert!(!error.to_string().contains(MARK), "{error}");
        assert!(!error.to_string().contains("/var/lib/arauto/"), "{error}");
    }

    #[test]
    fn the_process_environment_is_a_source() {
        // Only reads: a variable nobody sets.
        assert_eq!(
            ProcessEnv.get("ARAUTO_TEST_VARIABLE_THAT_IS_NEVER_SET"),
            None
        );
    }
    #[test]
    fn the_port_of_meta_s_webhook_opens_only_with_its_address() {
        let config = ServeConfig::read(&env(&FULL)).unwrap();
        assert_eq!(config.webhook, None);
        // The port named by a recipe, and no address yet: off, and the hub starts.
        let config = ServeConfig::read(&env(&with(names::LISTEN_WEBHOOK, "0.0.0.0:8446"))).unwrap();
        assert_eq!(config.webhook, None);
        let mut both = with(names::LISTEN_WEBHOOK, "0.0.0.0:8446");
        both.push((names::WEBHOOK_URL, "https://meta-webhook.example.com"));
        let webhook = ServeConfig::read(&env(&both)).unwrap().webhook.unwrap();
        assert_eq!(webhook.listen, "0.0.0.0:8446".parse().unwrap());
        assert_eq!(webhook.url.origin(), "https://meta-webhook.example.com");
        // The address without the port says which is missing.
        let error = ServeConfig::read(&env(&with(
            names::WEBHOOK_URL,
            "https://meta-webhook.example.com",
        )))
        .unwrap_err();
        assert_eq!(variables(&error), [names::LISTEN_WEBHOOK]);
        // Meta calls only https://, with no path.
        for bad in [
            "http://localhost:8446",
            "https://meta.example.com/x",
            "meta.example.com",
        ] {
            let mut pairs = with(names::LISTEN_WEBHOOK, "0.0.0.0:8446");
            pairs.push((names::WEBHOOK_URL, bad));
            let error = ServeConfig::read(&env(&pairs)).unwrap_err();
            assert_eq!(variables(&error), [names::WEBHOOK_URL], "{bad}");
        }
        // Never the address of another port.
        for taken in ["0.0.0.0:8443", "127.0.0.1:9000"] {
            let mut pairs = with(names::LISTEN_WEBHOOK, taken);
            pairs.push((names::WEBHOOK_URL, "https://meta-webhook.example.com"));
            let error = ServeConfig::read(&env(&pairs)).unwrap_err();
            assert_eq!(variables(&error), [names::LISTEN_WEBHOOK], "{taken}");
        }
        // The admin command reads the address alone.
        let read =
            |value: &'static str| WebhookConfig::read_url(&env(&[(names::WEBHOOK_URL, value)]));
        assert_eq!(
            read("https://meta-webhook.example.com")
                .unwrap()
                .unwrap()
                .origin(),
            "https://meta-webhook.example.com"
        );
        assert!(read("http://meta-webhook.example.com").is_err());
        assert_eq!(WebhookConfig::read_url(&env(&[])).unwrap(), None);
    }
}

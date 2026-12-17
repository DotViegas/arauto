//! The `arauto-hub` command. It only reads the arguments and the environment, calls the
//! functions of the library and prints what they report.
#![forbid(unsafe_code)]

use std::io::{BufRead, Write};
use std::process::ExitCode;
use std::sync::Arc;
use std::time::Duration;

use anyhow::Context;
use arauto_hub::admin::meta::PastedIds;
use arauto_hub::admin::orders::OrdersEdit;
use arauto_hub::admin::render::{self, Report, access, link, meta, orders, org, role, whatsapp};
use arauto_hub::admin::whatsapp::{PairMethod, Removal};
use arauto_hub::admin::{self, Session};
use arauto_hub::channel::{self, ChannelSettings};
use arauto_hub::check;
use arauto_hub::config::{ProcessEnv, PublicUrl, ServeConfig, StorageConfig, WebhookConfig};
use arauto_hub::core::access::{Grant, Scope, Verbs};
use arauto_hub::core::model::DeviceState;
use arauto_hub::db::{self, PoolOptions};
use arauto_hub::download;
use arauto_hub::engine::EngineSettings;
use arauto_hub::first_access;
use arauto_hub::mark::Mark;
use arauto_hub::meta::graph::HttpsGraph;
use arauto_hub::meta::setup::Step;
use arauto_hub::repo::alert::AlertFilter;
use arauto_hub::repo::approval::{ApproveOutcome, Recognition, Recognized};
use arauto_hub::vault::Vault;
use arauto_protocol::clock::{Clock, SystemClock};
use arauto_protocol::message::DeclaredText;
use clap::{Parser, Subcommand, ValueEnum};
use uuid::Uuid;

/// The Arauto hub.
#[derive(Debug, Parser)]
#[command(name = "arauto-hub", version, about)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Runs the hub.
    Serve,
    /// Asks the hub that runs on this machine whether it is up, by its internal port. Ends
    /// with 0 when it answers: what the health check of a container runs.
    Health,
    #[command(flatten)]
    Stored(StoredCommand),
}

/// The commands that open the database and the data folder.
#[derive(Debug, Subcommand)]
enum StoredCommand {
    /// Creates the master key, the audit mark, the organization and the key of the hub. Does
    /// not redo what exists.
    Init,
    /// Applies pending migrations to a database that already has data.
    Migrate {
        /// Says that a backup of the database was taken before migrating.
        #[arg(long = "i-have-a-backup")]
        i_have_a_backup: bool,
    },
    /// What the panel would do, run by a person on the machine of the hub.
    Admin {
        #[command(subcommand)]
        command: AdminCommand,
    },
    /// Development only: erases the database and the audit mark, together.
    DevReset {
        /// Confirms that everything in the database is to be erased.
        #[arg(long = "yes-erase-everything")]
        yes_erase_everything: bool,
    },
}

#[derive(Debug, Subcommand)]
enum AdminCommand {
    /// The situation, the public key of the hub and the restored mode.
    Status,
    #[command(flatten)]
    Installed(InstalledCommand),
}

/// The admin commands that need an installed hub.
#[derive(Debug, Subcommand)]
enum InstalledCommand {
    /// The lines of Hermes.
    Hermes {
        #[command(subcommand)]
        command: HermesCommand,
    },
    /// Issues an invite and shows the message for the Hermes (with --command, the block), to
    /// connect or to reconnect a Hermes.
    Invite {
        /// The name of the Hermes.
        name: String,
        /// Shows the block with the commands instead of the message.
        #[arg(long)]
        command: bool,
    },
    /// Approves the pending request of a Hermes with the code it answered.
    Approve {
        /// The name of the Hermes.
        name: String,
        /// The six digits the Hermes answered. Without it, the command asks.
        code: Option<String>,
        /// On a reconnect: the last use of the current device is recognized.
        #[arg(long, conflicts_with = "not_recognized")]
        recognized: bool,
        /// On a reconnect: the last use of the current device is NOT recognized.
        #[arg(long = "not-recognized")]
        not_recognized: bool,
    },
    /// Denies the pending request of a Hermes.
    Deny {
        /// The name of the Hermes.
        name: String,
    },
    /// Revokes a Hermes: its device, its request in progress and its issued invite.
    Revoke {
        /// The name of the Hermes.
        name: String,
    },
    /// The alerts the panel would show.
    Alerts {
        /// Marks one alert as seen.
        #[arg(long, value_name = "ID")]
        ack: Option<Uuid>,
        /// Shows the ones already seen too.
        #[arg(long)]
        all: bool,
        #[command(subcommand)]
        command: Option<AlertsCommand>,
    },
    /// The audit.
    Audit {
        /// How many of the last events to show.
        #[arg(long, value_name = "N", default_value_t = 50)]
        tail: u32,
    },
    /// The WhatsApp engine: where it is, its key, the secret of its events.
    Engine {
        #[command(subcommand)]
        command: EngineCommand,
    },
    /// The WhatsApp numbers and their pairing.
    Number {
        #[command(subcommand)]
        command: NumberCommand,
    },
    /// The matrix of accesses: what each Hermes may do on each number and in each chat.
    Access {
        #[command(subcommand)]
        command: AccessCommand,
    },
    /// The list of peers: which Hermes may send messages to which.
    Link {
        #[command(subcommand)]
        command: LinkCommand,
    },
    /// The org chart of the Hermes: levels, places, roles and links, for the admin to read.
    Org {
        #[command(subcommand)]
        command: OrgCommand,
    },
    /// The panel of the admin, in the browser.
    Panel {
        #[command(subcommand)]
        command: PanelCommand,
    },
    /// The database of the hub.
    Database {
        #[command(subcommand)]
        command: DatabaseCommand,
    },
    /// Checks the installation, like the window of the panel does: the addresses, the password
    /// of the database, the connector, the data folder and the engine. It changes nothing.
    Check,
    /// WhatsApp through Meta's official Cloud API.
    Whatsapp {
        #[command(subcommand)]
        command: WhatsappCommand,
    },
}

#[derive(Debug, Subcommand)]
enum WhatsappCommand {
    /// The official accounts (Meta's Cloud API): their guided setup, step by step, and their
    /// numbers.
    Official {
        /// The official account the command is about. It may be left out when the
        /// organization has exactly one; with more, it is needed (see `official account list`).
        #[arg(long, global = true, value_name = "NAME")]
        account: Option<String>,
        #[command(subcommand)]
        command: OfficialCommand,
    },
}

#[derive(Debug, Subcommand)]
enum OfficialCommand {
    /// The missions of the guided setup, with their state and the next one. It only reads.
    Guide,
    /// Saves the ids copied from Meta's screens. Each one is optional; one not given stays.
    Set {
        /// The Business portfolio ID, from Business settings.
        #[arg(long = "portfolio-id")]
        portfolio_id: Option<String>,
        /// The App ID, from the app's dashboard.
        #[arg(long = "app-id")]
        app_id: Option<String>,
        /// The Messaging account ID (formerly WhatsApp Business Account ID), from API Setup.
        #[arg(long = "messaging-account-id")]
        messaging_account_id: Option<String>,
        /// The Phone number ID, from API Setup.
        #[arg(long = "phone-number-id")]
        phone_number_id: Option<String>,
    },
    /// Sets the access key of Arauto (the key of the system user), read from the terminal
    /// without echo, never an argument. It is never shown again.
    SetKey,
    /// Sets the app secret, read from the terminal without echo, never an argument. It is
    /// never shown again.
    SetAppSecret,
    /// Checks with Meta what is saved: every step, or one. It asks Meta and records what it
    /// found.
    Check {
        /// Only this step, by its word (portfolio, app, app_secret, access_key, account,
        /// phone_number, webhook, app_subscribed, signed_event, display_name,
        /// business_verification).
        step: Option<String>,
    },
    /// Shows the address to paste into Meta's webhook settings and draws a new verify value,
    /// shown once and accepted for 15 minutes.
    Webhook,
    /// Subscribes the app to the Messaging account, so its events reach the app. It writes to
    /// Meta.
    SubscribeApp,
    /// Says a step Arauto cannot check is done (template_key, payment, app_live, and portfolio,
    /// display_name or business_verification when Meta does not show them).
    Tick {
        /// The step, by its word.
        step: String,
    },
    /// The numbers of the official engine: add one, its code, register it, or move one from
    /// WAHA.
    Number {
        #[command(subcommand)]
        command: OfficialNumberCommand,
    },
    /// The official accounts of the organization: list them, add one, remove one.
    Account {
        #[command(subcommand)]
        command: OfficialAccountCommand,
    },
}

#[derive(Debug, Subcommand)]
enum OfficialAccountCommand {
    /// Lists the official accounts: their state, their numbers and the next step of each. It
    /// only reads.
    List,
    /// Adds an official account with nothing set. Then set it up with `official --account NAME
    /// set` and the commands after it.
    Add {
        /// The name: lowercase letters, digits, hyphen and underscore, up to 32.
        name: String,
    },
    /// Removes an official account that has no numbers. Its keys and app secret are erased from
    /// Arauto; Meta keeps the portfolio, the app and the Messaging account.
    Remove {
        /// The name of the account.
        name: String,
        /// Says that its keys and app secret may be erased.
        #[arg(long = "erase-keys", required = true)]
        erase_keys: bool,
    },
}

#[derive(Debug, Subcommand)]
enum OfficialNumberCommand {
    /// Adds a number Meta already has (added in Meta's screens): unpaired until it is
    /// registered.
    Add {
        /// The alias the Hermes know it by.
        alias: String,
        /// Its telephone, with the country code.
        #[arg(long)]
        phone: String,
        /// The Phone number ID Meta shows for it.
        #[arg(long = "phone-number-id")]
        phone_number_id: String,
    },
    /// Asks Meta to send the code of the number to its telephone, by SMS or a voice call.
    RequestCode {
        /// The alias.
        alias: String,
        /// By a voice call instead of an SMS.
        #[arg(long)]
        voice: bool,
        /// The language of the message, like pt_BR.
        #[arg(long, default_value = "en_US")]
        language: String,
    },
    /// Gives Meta the code the telephone got, read from the terminal.
    VerifyCode {
        /// The alias.
        alias: String,
    },
    /// Registers the number on Meta's Cloud API with its two-step PIN, read from the terminal
    /// and never kept. Again after Meta approves a new display name, with the same PIN.
    Register {
        /// The alias.
        alias: String,
    },
    /// Moves a number of WAHA to the official engine: the same alias, accesses and chats. Meta
    /// registers the phone number id first, with the two-step PIN read from the terminal; only
    /// then the number moves, and the records of who gives a Hermes orders that name its
    /// telephone are removed in the same write. A refusal of Meta moves nothing.
    Move {
        /// The alias of the number of WAHA.
        alias: String,
        /// The Phone number ID Meta gave the number once it was added there.
        #[arg(long = "phone-number-id")]
        phone_number_id: String,
        /// Logs the session of WAHA out and deletes it with its history, instead of stopping it.
        #[arg(long = "erase-engine-history")]
        erase_engine_history: bool,
    },
}

#[derive(Debug, Subcommand)]
enum DatabaseCommand {
    /// Replaces the password of the database role with one the hub draws. Nobody sees it: it
    /// is kept in the data folder, and the hub uses it from then on.
    RotatePassword,
}

#[derive(Debug, Subcommand)]
enum PanelCommand {
    /// Issues the entry code of the panel: one use, 10 minutes. It is shown once, and the
    /// code issued before stops being accepted.
    Code,
}

#[derive(Debug, Subcommand)]
enum AlertsCommand {
    /// Who receives a note when a number or the engine stays down: with names, exactly these
    /// Hermes; with --off, none; with nothing, shows them.
    Notify {
        /// The Hermes that receive the alert notes.
        names: Vec<String>,
        /// No Hermes receives the alert notes any more.
        #[arg(long, conflicts_with = "names")]
        off: bool,
    },
}

#[derive(Debug, Subcommand)]
enum LinkCommand {
    /// Lets one Hermes send messages to another, or changes the wake mark of the link.
    Add {
        /// The Hermes that may send.
        from: String,
        /// The Hermes that receives.
        to: String,
        /// A message of FROM wakes TO (the mark alone is enough).
        #[arg(long)]
        wake: bool,
        /// The link back too, from TO to FROM, with the same wake mark.
        #[arg(long)]
        both: bool,
    },
    /// Takes the link from one Hermes to another away.
    Remove {
        /// The Hermes that could send.
        from: String,
        /// The Hermes that received.
        to: String,
        /// The link back too.
        #[arg(long)]
        both: bool,
    },
    /// Lists the links.
    List,
}

#[derive(Debug, Subcommand)]
enum OrgCommand {
    /// Shows the levels with their Hermes, the links with their kind and the version a publish
    /// starts from.
    Show,
    /// Publishes a draft (the JSON the panel sends) in one write, if the chart still is at VERSION.
    Publish {
        /// The file with the draft.
        file: std::path::PathBuf,
        /// The version the draft started from, as `admin org show` prints it.
        #[arg(long)]
        version: String,
    },
}

/// The verbs given on the command line.
#[derive(Debug, Clone, Copy, clap::Args)]
struct VerbArgs {
    /// See chats and messages, download files, see groups, contacts and the state.
    #[arg(long)]
    read: bool,
    /// Write, react, mark as read, type, forward, ask whether a telephone has WhatsApp.
    #[arg(long)]
    send: bool,
    /// Edit and delete messages.
    #[arg(long)]
    modify: bool,
    /// Be woken when a message arrives. Needs --read.
    #[arg(long)]
    wake: bool,
}

impl VerbArgs {
    const fn verbs(self) -> Verbs {
        Verbs {
            read: self.read,
            send: self.send,
            modify: self.modify,
            wake: self.wake,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum ScopeArg {
    /// Every chat of the number, those that come later included.
    All,
    /// Only the chats given a line with `access chat`.
    List,
}

#[derive(Debug, Subcommand)]
enum AccessCommand {
    /// Gives a Hermes an access to a number, or changes it whole: the scope and the verbs.
    Grant {
        /// The name of the Hermes.
        hermes: String,
        /// The alias of the number.
        number: String,
        /// Which chats the verbs reach.
        #[arg(long, value_enum)]
        scope: ScopeArg,
        #[command(flatten)]
        verbs: VerbArgs,
        /// May write first to someone who never talked to the number. Needs --send and
        /// --scope all.
        #[arg(long = "start-chats")]
        start_chats: bool,
    },
    /// Takes the access of a Hermes to a number away, with the lines of its chats.
    Remove {
        /// The name of the Hermes.
        hermes: String,
        /// The alias of the number.
        number: String,
    },
    /// Gives one chat its own verbs, which replace the verbs of the number there. With no
    /// verb, the chat is blocked.
    Chat {
        /// The name of the Hermes.
        hermes: String,
        /// The alias of the number.
        number: String,
        /// A telephone with the code of the country, an identifier of the engine, or an
        /// identifier shown by `access list`.
        chat: String,
        #[command(flatten)]
        verbs: VerbArgs,
    },
    /// Takes the line of one chat away.
    ChatRemove {
        /// The name of the Hermes.
        hermes: String,
        /// The alias of the number.
        number: String,
        /// The chat, as `access chat` takes it.
        chat: String,
    },
    /// Lists the accesses, with the lines of their chats.
    List {
        /// Only the accesses of this Hermes.
        hermes: Option<String>,
    },
    /// How long a chat must be quiet before its messages wake the Hermes: whoever writes
    /// usually sends a few messages in a row.
    WakeWait {
        /// The name of the Hermes.
        hermes: String,
        /// The alias of the number.
        number: String,
        /// Seconds, from 0 (at once) to 60. An access starts with 6.
        seconds: u32,
    },
}

#[derive(Debug, Subcommand)]
enum EngineCommand {
    /// Creates the engine, or changes its addresses.
    Set {
        /// Where the hub reaches the engine: http://host:port, on the private network.
        #[arg(long)]
        url: String,
        /// Where the engine reaches the internal port of the hub: http://host:port, with no
        /// underscore in the name.
        #[arg(long = "events-url")]
        events_url: String,
    },
    /// Sets the key of the API of the engine, read from the terminal (never an argument).
    SetKey,
    /// Draws a new secret for the events of the engine. It is never shown.
    NewEventsSecret,
    /// The engine: its addresses, whether its secrets are set, the version seen.
    Show,
    /// Asks the engine whether it is healthy.
    Health,
    /// Asks the engine its version, and says whether it is one the hub was checked against.
    Version,
}

/// Whether the steps are shown.
#[derive(Debug, Clone, Copy, clap::ValueEnum)]
enum StepsWord {
    /// Shown.
    On,
    /// Not shown.
    Off,
}

/// The roles a number can be given.
#[derive(Debug, Clone, Copy, clap::ValueEnum)]
enum RoleWord {
    /// Public service: what people write is data.
    Public,
    /// Orders for one Hermes, from a list of telephones.
    Orders,
    /// Both: the listed telephones give orders to one Hermes, everyone else is served as the
    /// public.
    Both,
}

impl From<RoleWord> for arauto_hub::repo::number::NumberRole {
    fn from(word: RoleWord) -> Self {
        match word {
            RoleWord::Public => Self::Public,
            RoleWord::Orders => Self::Orders,
            RoleWord::Both => Self::Both,
        }
    }
}

#[derive(Debug, Subcommand)]
enum NumberCommand {
    /// Adds a number, unpaired.
    Add {
        /// The alias: lowercase letters, digits, hyphen and underscore, up to 32.
        alias: String,
        /// The telephone, with the code of the country.
        phone: String,
    },
    /// Lists the numbers.
    List {
        /// Shows the removed ones too.
        #[arg(long)]
        all: bool,
    },
    /// What a number is for: public service (the default), orders for one Hermes from a list of
    /// telephones, or both. Without a role it only shows. The list is replaced whole; `public`
    /// clears the list and the Hermes. Orders and both only on a number of WAHA.
    Role {
        /// The alias of the number.
        alias: String,
        /// `public`, `orders` or `both`. Left out, the command only shows what the number is for.
        #[arg(value_enum)]
        role: Option<RoleWord>,
        /// For `orders` and `both`: the Hermes that takes the orders. It needs read, send and be
        /// woken on the number, and no other Hermes may have access there.
        #[arg(long, value_name = "NAME")]
        hermes: Option<String>,
        /// For `orders` and `both`: a telephone that gives orders, with the code of the country.
        /// Repeat it;
        /// at most 16. A telephone typed here is never printed back.
        #[arg(long = "telephone", value_name = "PHONE")]
        telephones: Vec<String>,
    },
    /// The steps of the order runs: while a Hermes works on an order, the person who gave it sees
    /// in that chat the name of each tool it starts. Without `on` or `off` it only shows. Only a
    /// number that takes orders can show steps.
    Steps {
        /// The alias of the number.
        alias: String,
        /// `on` or `off`. Left out, the command only shows.
        #[arg(value_enum)]
        state: Option<StepsWord>,
    },
    /// Pairs a number: shows a QR (or, with --code, a code to type on the telephone).
    Pair {
        /// The alias of the number.
        alias: String,
        /// A code to type on the telephone instead of a QR.
        #[arg(long)]
        code: bool,
    },
    /// Disconnects a number: its session stops, without leaving WhatsApp.
    Disconnect {
        /// The alias of the number.
        alias: String,
    },
    /// Restarts a failed session of the engine.
    Restart {
        /// The alias of the number.
        alias: String,
    },
    /// Accepts the new telephone of a swapped number.
    Confirm {
        /// The alias of the number.
        alias: String,
    },
    /// Undoes the pairing of a swapped number. Leaving WhatsApp erases the history the
    /// engine keeps.
    Unpair {
        /// The alias of the number.
        alias: String,
        /// Says that the history the engine keeps of this number may be erased.
        #[arg(long = "erase-engine-history", required = true)]
        erase_engine_history: bool,
    },
    /// Removes a number: every access to it ends.
    #[command(group = clap::ArgGroup::new("removal").required(true).args(["keep_in_engine", "erase_engine_history"]))]
    Remove {
        /// The alias of the number.
        alias: String,
        /// Stops its session and keeps it in the engine, with its history.
        #[arg(long = "keep-in-engine")]
        keep_in_engine: bool,
        /// Leaves WhatsApp and deletes its session: the engine erases its history.
        #[arg(long = "erase-engine-history")]
        erase_engine_history: bool,
    },
}

#[derive(Debug, Subcommand)]
enum HermesCommand {
    /// Creates a Hermes line.
    Add {
        /// The name: lowercase letters, digits, hyphen and underscore, up to 32.
        name: String,
    },
    /// Lists the Hermes lines.
    List {
        /// Shows the removed ones too.
        #[arg(long)]
        all: bool,
    },
    /// Removes a Hermes line. Its name is never used again.
    Remove {
        /// The name of the Hermes.
        name: String,
    },
    /// Records the telephone a Hermes's WhatsApp runs on and who gives it orders there, or that its orders come from outside WhatsApp. No Hermes can write in that chat through Arauto.
    Whatsapp {
        /// The name of the Hermes.
        name: String,
        /// The telephone the Hermes's own WhatsApp runs on, or none.
        #[arg(long = "takes-orders-on", value_name = "PHONE|none")]
        takes_orders_on: Option<String>,
        /// Its own WhatsApp gives it orders, in the chat with itself.
        #[arg(
            long = "self-chat",
            conflicts_with_all = ["orders_from", "orders_outside_whatsapp"]
        )]
        self_chat: bool,
        /// A telephone that gives the Hermes orders, not the one its WhatsApp runs on. Repeat it; none clears the list.
        #[arg(long = "orders-from", value_name = "PHONE|none")]
        orders_from: Vec<String>,
        /// Its orders come from outside WhatsApp (another conversation platform, like Telegram): Arauto refuses nothing for it. It clears the recorded telephones.
        #[arg(long = "orders-outside-whatsapp", conflicts_with_all = ["self_chat", "orders_from"])]
        orders_outside_whatsapp: bool,
    },
}

/// How many alerts `admin alerts` shows.
const ALERTS_SHOWN: u32 = 200;

/// The system user that is running the command, as a declared text for the audit.
fn os_user() -> DeclaredText {
    let name = std::env::var("USER")
        .or_else(|_| std::env::var("USERNAME"))
        .unwrap_or_default();
    let name = DeclaredText::lossy(name.trim());
    if name.as_str().is_empty() {
        DeclaredText::lossy("unknown")
    } else {
        name
    }
}

/// Asks for the verification code on the terminal.
fn ask_code() -> anyhow::Result<String> {
    let mut out = std::io::stdout().lock();
    write!(
        out,
        "Type the verification code the Hermes answered in the command channel: "
    )?;
    out.flush()?;
    let mut line = String::new();
    std::io::stdin()
        .lock()
        .read_line(&mut line)
        .context("could not read the code")?;
    Ok(line)
}

async fn run(command: Command) -> anyhow::Result<Report> {
    let command = match command {
        Command::Serve => return serve().await,
        Command::Health => return health().await,
        Command::Stored(command) => command,
    };
    let now = SystemClock.now_ms();
    let storage = StorageConfig::read(&ProcessEnv)?;
    let options = PoolOptions {
        size: 2,
        acquire_timeout: Duration::from_secs(5),
    };
    let pool = db::open(&storage, options).await?;
    let mark = Mark::new(&storage.data_dir);
    match command {
        StoredCommand::Init => {
            let outcome = admin::init(
                &pool,
                &storage.data_dir,
                &os_user(),
                storage.allow_unsafe_db,
                now,
            )
            .await?;
            Ok(render::init(&outcome))
        }
        StoredCommand::Migrate { i_have_a_backup } => Ok(render::migrate(
            &admin::migrate(&pool, i_have_a_backup, now).await?,
        )),
        StoredCommand::DevReset {
            yes_erase_everything,
        } => {
            admin::dev_reset(&pool, &mark, yes_erase_everything).await?;
            Ok(Report {
                text: "The database and the audit mark were erased. Run `arauto-hub init`.\n"
                    .to_owned(),
                done: true,
            })
        }
        StoredCommand::Admin {
            command: AdminCommand::Status,
        } => Ok(render::status(&admin::status(&pool, &mark).await?)),
        StoredCommand::Admin {
            command: AdminCommand::Installed(command),
        } => {
            // A commit the server may lose would later read as a restored database.
            db::check_durability(&pool, storage.allow_unsafe_db).await?;
            let session = Session::open(pool, mark, os_user()).await?;
            let mut report = run_installed(&session, &storage, command, now).await?;
            // While the restored mode is on, every screen says so (C11).
            if let Some(notice) = session
                .installation()
                .await?
                .as_ref()
                .and_then(render::restored_notice)
            {
                report.text.insert_str(0, &notice);
            }
            Ok(report)
        }
    }
}

/// `arauto-hub serve`: the hub, until SIGTERM (Ctrl+C on Windows).
async fn serve() -> anyhow::Result<Report> {
    // Listening starts here, so a request to stop during the start is not lost.
    let shutdown = arauto_platform::shutdown_signal()?;
    arauto_hub::logging::init_stderr();
    let config = ServeConfig::read(&ProcessEnv)?;
    install_if_new(&config.storage).await?;
    let (served_files, listed) = downloads()?;
    if arauto_hub::bundle::known_for(&listed).is_some() {
        tracing::info!("the connectors served are the ones this hub was built with");
    } else {
        tracing::info!(
            "the hub does not know the build of the connectors it serves: no message carries version numbers"
        );
    }
    let options = channel::Options {
        settings: ChannelSettings::default(),
        downloads: served_files,
        ..channel::Options::default()
    };
    let running = channel::start(&config, options, Arc::new(SystemClock)).await?;
    tracing::info!(
        connectors = %running.connectors_addr(),
        internal = %running.internal_addr(),
        "the hub is up"
    );
    match running.panel_addr() {
        Some(panel) => {
            tracing::info!(%panel, "the panel of the admin is listening");
        }
        None => tracing::info!(
            "the hub has no panel: ARAUTO_LISTEN_PANEL and ARAUTO_PANEL_URL are not set"
        ),
    }
    match running.webhook_addr() {
        Some(webhook) => tracing::info!(%webhook, "the port of Meta's webhook is listening"),
        None if config.webhook.is_none()
            && std::env::var_os(arauto_hub::config::names::LISTEN_WEBHOOK).is_some() =>
        {
            tracing::info!(
                "the port of Meta's webhook is off until ARAUTO_WEBHOOK_URL is set: the address Meta calls"
            );
        }
        None => {}
    }
    match running.agents_addr() {
        Some(agents) => {
            tracing::info!(%agents, "the port of the agents of other platforms is listening");
        }
        None if config.agents.is_none()
            && std::env::var_os(arauto_hub::config::names::LISTEN_AGENTS).is_some() =>
        {
            tracing::info!(
                "the port of the agents of other platforms is off until ARAUTO_AGENTS_URL is set: the address they reach"
            );
        }
        None => {}
    }
    // The block with the start code, and the task that repeats it while the code is unspent.
    // The first thing a hub with no panel says is that, in the same place.
    let first_access =
        first_access::start(running.hub(), Arc::new(first_access::Stderr), os_user()).await;
    shutdown.await;
    tracing::info!("the hub is stopping");
    first_access.stop().await;
    running.stop().await;
    Ok(Report {
        text: "The hub stopped.\n".to_owned(),
        done: true,
    })
}

/// A hub that starts on an empty database installs itself, so that an installation needs no
/// command before the first start ([`admin::install_if_new`]).
async fn install_if_new(storage: &StorageConfig) -> anyhow::Result<()> {
    let options = PoolOptions {
        size: 2,
        acquire_timeout: Duration::from_secs(5),
    };
    let pool = db::open(storage, options).await?;
    let installed = admin::install_if_new(
        &pool,
        &storage.data_dir,
        &os_user(),
        storage.allow_unsafe_db,
        SystemClock.now_ms(),
    )
    .await;
    pool.close().await;
    if let Some(installed) = installed? {
        tracing::info!(
            hub_key = %installed.hub_key.to_text(),
            "the database was empty: the hub installed itself"
        );
    }
    Ok(())
}

/// The files of the folder of downloads, when the environment names one.
fn downloads() -> anyhow::Result<(channel::Downloads, Vec<download::Listed>)> {
    match std::env::var_os(download::DOWNLOAD_DIR) {
        Some(dir) if !dir.is_empty() => download::load(std::path::Path::new(&dir))
            .with_context(|| format!("could not read the folder of {}", download::DOWNLOAD_DIR)),
        _ => Ok((channel::Downloads::empty(), Vec::new())),
    }
}

/// `arauto-hub health`: one request to the internal port of the hub of this machine.
async fn health() -> anyhow::Result<Report> {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let listen = std::env::var(arauto_hub::config::names::LISTEN_INTERNAL)
        .context("ARAUTO_LISTEN_INTERNAL is not set")?;
    let listen: std::net::SocketAddr = listen
        .parse()
        .context("ARAUTO_LISTEN_INTERNAL is not an address with a port")?;
    // The hub may listen on every address: it is asked on this machine.
    let address = if listen.ip().is_unspecified() {
        let local: std::net::IpAddr = if listen.is_ipv4() {
            std::net::Ipv4Addr::LOCALHOST.into()
        } else {
            std::net::Ipv6Addr::LOCALHOST.into()
        };
        std::net::SocketAddr::new(local, listen.port())
    } else {
        listen
    };
    let asked = async {
        let mut stream = tokio::net::TcpStream::connect(address).await.ok()?;
        let request = format!(
            "GET {} HTTP/1.1\r\nHost: {address}\r\nConnection: close\r\n\r\n",
            channel::HEALTH_PATH
        );
        stream.write_all(request.as_bytes()).await.ok()?;
        let mut head = [0u8; 64];
        let read = stream.read(&mut head).await.ok()?;
        let line = std::str::from_utf8(head.get(..read)?).ok()?;
        Some(line.starts_with("HTTP/1.1 200"))
    };
    let up = matches!(
        tokio::time::timeout(Duration::from_secs(3), asked).await,
        Ok(Some(true))
    );
    Ok(Report {
        text: if up {
            "The hub is up.\n".to_owned()
        } else {
            "The hub does not answer on its internal port.\n".to_owned()
        },
        done: up,
    })
}

/// Opens the master key: the commands of the engine and of the numbers need it.
async fn vault(storage: &StorageConfig) -> anyhow::Result<Vault> {
    let data_dir = storage.data_dir.clone();
    Ok(tokio::task::spawn_blocking(move || Vault::open(&data_dir))
        .await
        .context("could not open the master key")??)
}

/// Reads the key of the engine from the terminal: one line, never an argument, so that it
/// stays out of the history of the shell.
fn read_key() -> anyhow::Result<zeroize::Zeroizing<String>> {
    let mut out = std::io::stdout().lock();
    write!(
        out,
        "Paste the key of the API of the engine and press Enter: "
    )?;
    out.flush()?;
    let mut line = zeroize::Zeroizing::new(String::new());
    std::io::stdin()
        .lock()
        .read_line(&mut line)
        .context("could not read the key")?;
    Ok(line)
}

async fn run_engine(
    session: &Session,
    storage: &StorageConfig,
    command: EngineCommand,
    now: i64,
) -> anyhow::Result<Report> {
    if let EngineCommand::Show = command {
        return Ok(whatsapp::engine_show(session.engine_show().await?.as_ref()));
    }
    let vault = vault(storage).await?;
    Ok(match command {
        EngineCommand::Set { url, events_url } => {
            whatsapp::engine_set(session.engine_set(&vault, &url, &events_url, now).await?)
        }
        EngineCommand::SetKey => {
            let typed = read_key()?;
            session.engine_set_key(&vault, &typed, now).await?;
            whatsapp::engine_secret("The key of the engine was set")
        }
        EngineCommand::NewEventsSecret => {
            session.engine_new_events_secret(&vault, now).await?;
            whatsapp::engine_secret("A new secret of the events was drawn")
        }
        EngineCommand::Health => match session.engine_health(&vault).await {
            Ok(()) => whatsapp::engine_health(Ok(()), None),
            Err(admin::AdminError::Engine(error)) => {
                let origin = session.engine_show().await?.map(|row| row.origin());
                whatsapp::engine_health(Err(error), origin)
            }
            Err(other) => return Err(other.into()),
        },
        EngineCommand::Version => {
            whatsapp::engine_version(&session.engine_version(&vault, now).await?)
        }
        EngineCommand::Show => whatsapp::engine_show(session.engine_show().await?.as_ref()),
    })
}

async fn run_number(
    session: &Session,
    storage: &StorageConfig,
    command: NumberCommand,
    now: i64,
) -> anyhow::Result<Report> {
    let vault = vault(storage).await?;
    Ok(match command {
        NumberCommand::Add { alias, phone } => {
            whatsapp::number_added(&session.number_add(&vault, &alias, &phone, now).await?)
        }
        NumberCommand::List { all } => {
            let mut listed = Vec::new();
            for number in session.number_list(all).await? {
                let phone = session.number_phone(&vault, &number).await.ok();
                listed.push((number, phone));
            }
            whatsapp::number_list(&listed, &session.orders_for_the_list().await?)
        }
        NumberCommand::Role {
            alias,
            role: word,
            hermes,
            telephones,
        } => {
            let asked = word.is_some();
            let outcome = match word {
                Some(word) => {
                    session
                        .number_role_set(
                            &vault,
                            &alias,
                            word.into(),
                            hermes.as_deref(),
                            &telephones,
                            now,
                        )
                        .await?
                }
                None => session.number_role_show(&vault, &alias).await?,
            };
            role::role(&outcome, asked)
        }
        NumberCommand::Steps { alias, state } => {
            let result = session
                .number_steps_set(&alias, state.map(|word| matches!(word, StepsWord::On)), now)
                .await?;
            role::steps(&result)
        }
        NumberCommand::Pair { alias, code } => {
            let method = if code {
                PairMethod::Code
            } else {
                PairMethod::Qr
            };
            let outcome = session
                .number_pair(
                    &vault,
                    &alias,
                    method,
                    &EngineSettings::default(),
                    &SystemClock,
                    |shown| print!("{}", whatsapp::shown(&shown)),
                )
                .await?;
            whatsapp::paired(&alias, &outcome)
        }
        NumberCommand::Disconnect { alias } => whatsapp::number_changed(
            "was disconnected",
            &session.number_disconnect(&vault, &alias, now).await?,
        ),
        NumberCommand::Restart { alias } => whatsapp::number_changed(
            "was restarted",
            &session.number_restart(&vault, &alias, now).await?,
        ),
        NumberCommand::Confirm { alias } => {
            whatsapp::number_confirmed(&session.number_confirm(&alias, now).await?)
        }
        NumberCommand::Unpair { alias, .. } => whatsapp::number_changed(
            "left WhatsApp and its pairing was undone",
            &session.number_unpair(&vault, &alias, now).await?,
        ),
        NumberCommand::Remove {
            alias,
            erase_engine_history,
            ..
        } => {
            let removal = if erase_engine_history {
                Removal::EraseEngineHistory
            } else {
                Removal::KeepInEngine
            };
            whatsapp::number_changed(
                "was removed",
                &session.number_remove(&vault, &alias, removal, now).await?,
            )
        }
    })
}

async fn run_access(
    session: &Session,
    storage: &StorageConfig,
    command: AccessCommand,
    now: i64,
) -> anyhow::Result<Report> {
    Ok(match command {
        AccessCommand::Grant {
            hermes,
            number,
            scope,
            verbs,
            start_chats,
        } => {
            let grant = Grant {
                scope: match scope {
                    ScopeArg::All => Scope::All,
                    ScopeArg::List => Scope::List,
                },
                verbs: verbs.verbs(),
                can_start_chats: start_chats,
            };
            access::granted(
                &hermes,
                &number,
                &session.access_grant(&hermes, &number, grant, now).await?,
            )
        }
        AccessCommand::Remove { hermes, number } => access::removed(
            &hermes,
            &number,
            session.access_remove(&hermes, &number, now).await?,
        ),
        AccessCommand::Chat {
            hermes,
            number,
            chat,
            verbs,
        } => {
            let vault = vault(storage).await?;
            access::chat_changed(
                &hermes,
                &number,
                &session
                    .access_chat(&vault, &hermes, &number, &chat, verbs.verbs(), now)
                    .await?,
            )
        }
        AccessCommand::ChatRemove {
            hermes,
            number,
            chat,
        } => {
            let vault = vault(storage).await?;
            access::chat_changed(
                &hermes,
                &number,
                &session
                    .access_chat_remove(&vault, &hermes, &number, &chat, now)
                    .await?,
            )
        }
        AccessCommand::WakeWait {
            hermes,
            number,
            seconds,
        } => access::wake_wait(
            &hermes,
            &number,
            seconds,
            session
                .access_wake_wait(&hermes, &number, seconds, now)
                .await?,
        ),
        AccessCommand::List { hermes } => {
            let vault = vault(storage).await?;
            access::list(&session.access_list(&vault, hermes.as_deref()).await?)
        }
    })
}

async fn run_installed(
    session: &Session,
    storage: &StorageConfig,
    command: InstalledCommand,
    now: i64,
) -> anyhow::Result<Report> {
    Ok(match command {
        InstalledCommand::Hermes { command } => match command {
            HermesCommand::Add { name } => {
                let hermes = session.hermes_add(&name, now).await?;
                render::hermes_added(hermes.name.as_str())
            }
            HermesCommand::List { all } => render::hermes_list(&session.hermes_list(all).await?),
            HermesCommand::Remove { name } => {
                // The record of who gives it orders goes with the Hermes: say what that ends.
                let had_a_record = match vault(storage).await {
                    Ok(vault) => session
                        .hermes_orders_show(&vault, &name)
                        .await
                        .is_ok_and(|shown| !shown.after.protects_nothing()),
                    Err(_) => false,
                };
                let mut report = render::hermes_removed(&session.hermes_remove(&name, now).await?);
                if had_a_record {
                    report.text.push_str(&orders::removal_line(&name));
                }
                report
            }
            HermesCommand::Whatsapp {
                name,
                takes_orders_on,
                self_chat,
                orders_from,
                orders_outside_whatsapp,
            } => {
                let vault = vault(storage).await?;
                let edit = OrdersEdit {
                    takes_orders_on: takes_orders_on.map(Some),
                    self_chat,
                    orders_from: (!orders_from.is_empty()).then_some(orders_from),
                    outside_whatsapp: orders_outside_whatsapp,
                };
                let asked = !edit.is_empty();
                let outcome = if asked {
                    session.hermes_orders_set(&vault, &name, &edit, now).await?
                } else {
                    session.hermes_orders_show(&vault, &name).await?
                };
                orders::orders(&outcome, asked)
            }
        },
        InstalledCommand::Invite { name, command } => {
            let public_url = PublicUrl::read(&ProcessEnv)?;
            let listed = downloads()?.1;
            let served = arauto_hub::core::reconnect::Served::of(
                &listed,
                arauto_hub::bundle::known_for(&listed),
            );
            render::block(
                &session
                    .invite_serving(&name, &public_url, &served, now)
                    .await?,
                &listed,
                now,
                if command {
                    render::Shown::Command
                } else {
                    render::Shown::Sentence
                },
            )
        }
        InstalledCommand::Approve {
            name,
            code,
            recognized,
            not_recognized,
        } => {
            let recognition = match (recognized, not_recognized) {
                (true, _) => Some(Recognition::Recognized),
                (_, true) => Some(Recognition::NotRecognized),
                _ => None,
            };
            approve(session, &name, code, recognition, now).await?
        }
        InstalledCommand::Deny { name } => render::denied(&name, session.deny(&name, now).await?),
        InstalledCommand::Revoke { name } => {
            render::revoked(&name, &session.revoke(&name, now).await?)
        }
        InstalledCommand::Alerts {
            command: Some(AlertsCommand::Notify { names, off }),
            ..
        } => {
            if names.is_empty() && !off {
                render::notify(&session.alerts_notify_show().await?)
            } else {
                render::notify(&session.alerts_notify_set(&names, off, now).await?)
            }
        }
        InstalledCommand::Alerts { ack: Some(id), .. } => {
            render::acknowledged(session.acknowledge(id, now).await?)
        }
        InstalledCommand::Alerts { ack: None, all, .. } => {
            let filter = if all {
                AlertFilter::All
            } else {
                AlertFilter::Unseen
            };
            render::alerts(
                &session.alerts(filter, ALERTS_SHOWN).await?,
                &session.unknown_devices(ALERTS_SHOWN).await?,
            )
        }
        InstalledCommand::Audit { tail } => render::audit(&session.audit(tail).await?),
        InstalledCommand::Engine { command } => run_engine(session, storage, command, now).await?,
        InstalledCommand::Number { command } => run_number(session, storage, command, now).await?,
        InstalledCommand::Access { command } => run_access(session, storage, command, now).await?,
        InstalledCommand::Link { command } => match command {
            LinkCommand::Add {
                from,
                to,
                wake,
                both,
            } => link::linked(&session.link_add(&from, &to, wake, both, now).await?),
            LinkCommand::Remove { from, to, both } => {
                link::unlinked(&session.link_remove(&from, &to, both, now).await?)
            }
            LinkCommand::List => link::list(&session.link_list().await?),
        },
        InstalledCommand::Org { command } => match command {
            OrgCommand::Show => org::show(&session.org_chart().await?),
            OrgCommand::Publish { file, version } => {
                let base = arauto_hub::core::org::ChartVersion::parse_hex(version.trim())
                    .ok_or_else(|| {
                        anyhow::anyhow!("the version is 64 lowercase hexadecimal digits")
                    })?;
                let size = std::fs::metadata(&file)?.len();
                anyhow::ensure!(
                    size <= arauto_hub::core::org::PUBLISH_FORM_MAX as u64,
                    "the draft is too large to publish"
                );
                let text = std::fs::read_to_string(&file)?;
                match arauto_hub::core::org::Draft::parse(&text) {
                    Ok(draft) => org::published(&session.org_publish(&draft, base, now).await?),
                    Err(reason) => Report {
                        text: format!("{reason} Nothing was published.\n"),
                        done: false,
                    },
                }
            }
        },
        InstalledCommand::Panel {
            command: PanelCommand::Code,
        } => {
            // Where the panel is, when this environment says it: only to tell where to type.
            let address = std::env::var(arauto_hub::config::names::PANEL_URL)
                .ok()
                .and_then(|text| PublicUrl::parse(text.trim()).ok())
                .map(|url| url.origin());
            render::panel_code(&session.panel_code(now).await?, address.as_deref(), now)
        }
        InstalledCommand::Database {
            command: DatabaseCommand::RotatePassword,
        } => render::database_password(&session.rotate_database_password(storage, now).await?),
        InstalledCommand::Check => {
            // The addresses are the ones this environment names; what only the running hub sees
            // (the address of whoever reads the window) the window says and this does not.
            let rows = session.check(storage, &downloads()?.1, &ProcessEnv).await?;
            Report {
                text: check::print(&rows),
                done: true,
            }
        }
        InstalledCommand::Whatsapp {
            command: WhatsappCommand::Official { account, command },
        } => run_official(session, storage, account.as_deref(), command, now).await?,
    })
}

/// A step of the guided setup named on the command line.
fn step_word(word: &str) -> anyhow::Result<Step> {
    Step::parse(word.trim()).ok_or_else(|| {
        let words: Vec<&str> = Step::ALL.iter().map(|step| step.as_str()).collect();
        anyhow::anyhow!("not a step: the steps are {}", words.join(", "))
    })
}

/// `--account` is refused on the commands that do not use it: `official account list`, `add` and
/// `remove` name their account (or none) in the command itself, so a different one in the
/// option would be ignored in silence.
fn refuse_account_option(account: Option<&str>, command: &OfficialCommand) -> anyhow::Result<()> {
    if account.is_some() && matches!(command, OfficialCommand::Account { .. }) {
        anyhow::bail!(
            "--account does not apply to `official account list`, `add` or `remove`: they name the account themselves (`official account add NAME`, `official account remove NAME`)"
        );
    }
    Ok(())
}

/// `admin whatsapp official ...`.
async fn run_official(
    session: &Session,
    storage: &StorageConfig,
    account: Option<&str>,
    command: OfficialCommand,
    now: i64,
) -> anyhow::Result<Report> {
    let vault = vault(storage).await?;
    let webhook_url = WebhookConfig::read_url(&ProcessEnv)?;
    let graph = HttpsGraph::meta();
    refuse_account_option(account, &command)?;
    // The accounts themselves are managed without naming one.
    if let OfficialCommand::Account { command } = command {
        return Ok(match command {
            OfficialAccountCommand::List => meta::accounts(&session.meta_accounts().await?),
            OfficialAccountCommand::Add { name } => {
                meta::account_added(&session.official_account_add(&vault, &name, now).await?)
            }
            OfficialAccountCommand::Remove { name, .. } => {
                session.official_account_remove(&name, now).await?;
                meta::account_removed(&name)
            }
        });
    }
    // The account the command is about: the one named, else the only one. With several and
    // none named, it asks for one.
    // The code, the verification and the registration of a number are the number's own: its
    // account is the one it was added to.
    let of_the_number = matches!(
        &command,
        OfficialCommand::Number {
            command: OfficialNumberCommand::RequestCode { .. }
                | OfficialNumberCommand::VerifyCode { .. }
                | OfficialNumberCommand::Register { .. }
        }
    );
    // `--account` on one of these three names the account the number must be in: it is checked
    // against the number's own, and nothing is sent when it is another. Left out, the number's
    // own account is used; the account `main` is never chosen for it.
    let named = if of_the_number {
        match account {
            Some(name) => Some(session.meta_account_named(name).await?.engine_id),
            None => None,
        }
    } else {
        None
    };
    let account = if of_the_number {
        None
    } else {
        session
            .meta_account_for(account)
            .await?
            .map(|engine| engine.engine_id)
    };
    Ok(match command {
        OfficialCommand::Account { .. } => unreachable!("handled above"),
        OfficialCommand::Guide => meta::guide(
            &session
                .meta_guide_in(account, &vault, webhook_url.as_ref())
                .await?,
        ),
        OfficialCommand::Set {
            portfolio_id,
            app_id,
            messaging_account_id,
            phone_number_id,
        } => {
            let pasted = PastedIds {
                portfolio: portfolio_id.as_deref(),
                app: app_id.as_deref(),
                account: messaging_account_id.as_deref(),
                phone_number: phone_number_id.as_deref(),
            };
            meta::ids_set(
                &session
                    .meta_set_ids_in(account, &vault, &pasted, now)
                    .await?,
            )
        }
        OfficialCommand::SetKey => {
            let typed = read_secret("Paste the access key of the system user and press Enter: ")?;
            session
                .meta_set_key_in(account, &vault, &typed, now)
                .await?;
            meta::secret_set("The access key")
        }
        OfficialCommand::SetAppSecret => {
            let typed = read_secret("Paste the app secret and press Enter: ")?;
            session
                .meta_set_app_secret_in(account, &vault, &typed, now)
                .await?;
            meta::secret_set("The app secret")
        }
        OfficialCommand::Check { step } => {
            let step = step.as_deref().map(step_word).transpose()?;
            meta::findings(
                &session
                    .meta_check_in(account, &vault, &graph, step, now)
                    .await?,
            )
        }
        OfficialCommand::Webhook => {
            let (issued, address) = session
                .meta_verify_value_in(account, &vault, webhook_url.as_ref(), now)
                .await?;
            meta::verify_value(&issued, address.as_deref())
        }
        OfficialCommand::SubscribeApp => meta::findings(&[session
            .meta_subscribe_app_in(account, &vault, &graph, now)
            .await?]),
        OfficialCommand::Tick { step } => {
            let step = step_word(&step)?;
            session.meta_tick_in(account, step, now).await?;
            meta::ticked(step)
        }
        OfficialCommand::Number { command } => match command {
            OfficialNumberCommand::Add {
                alias,
                phone,
                phone_number_id,
            } => meta::official_number(
                &session
                    .official_add_in(account, &vault, &alias, &phone, &phone_number_id, now)
                    .await?,
                "Added",
            ),
            OfficialNumberCommand::RequestCode {
                alias,
                voice,
                language,
            } => {
                let method = if voice {
                    arauto_hub::meta::cloud::CodeMethod::Voice
                } else {
                    arauto_hub::meta::cloud::CodeMethod::Sms
                };
                session
                    .official_request_code_in(named, &vault, &graph, &alias, method, &language)
                    .await?;
                meta::asked("Meta is sending the code to the telephone.")
            }
            OfficialNumberCommand::VerifyCode { alias } => {
                let typed = read_secret("Type the code the telephone got and press Enter: ")?;
                session
                    .official_verify_code_in(named, &vault, &graph, &alias, &typed)
                    .await?;
                meta::asked("Meta verified the number.")
            }
            OfficialNumberCommand::Register { alias } => {
                let typed = read_secret("Type the two-step PIN (6 digits) and press Enter: ")?;
                meta::official_number(
                    &session
                        .official_register_in(named, &vault, &graph, &alias, &typed, now)
                        .await?,
                    "Registered",
                )
            }
            OfficialNumberCommand::Move {
                alias,
                phone_number_id,
                erase_engine_history,
            } => {
                let typed = read_secret("Type the two-step PIN (6 digits) and press Enter: ")?;
                let (moved, left) = session
                    .official_register_and_move_in(
                        account,
                        &vault,
                        &graph,
                        &alias,
                        &phone_number_id,
                        &typed,
                        erase_engine_history,
                        now,
                    )
                    .await?;
                meta::moved(&moved, left)
            }
        },
    })
}

/// Reads a secret from the terminal: one line, never an argument, so that it stays out of the
/// history of the shell. On a terminal of Unix the echo is turned off while it is typed, with the
/// system's `stty`, and turned on again whatever happens.
fn read_secret(prompt: &str) -> anyhow::Result<zeroize::Zeroizing<String>> {
    use std::io::IsTerminal;
    let mut out = std::io::stdout().lock();
    write!(out, "{prompt}")?;
    out.flush()?;
    let hide = cfg!(unix) && std::io::stdin().is_terminal();
    let echo = |on: bool| {
        if hide {
            let _ = std::process::Command::new("stty")
                .arg(if on { "echo" } else { "-echo" })
                .stdin(std::process::Stdio::inherit())
                .status();
        }
    };
    echo(false);
    let mut line = zeroize::Zeroizing::new(String::new());
    let read = std::io::stdin().lock().read_line(&mut line);
    echo(true);
    if hide {
        writeln!(out)?;
    }
    read.context("could not read the secret")?;
    Ok(line)
}

/// `admin approve`: shows the request, asks what is missing and approves.
async fn approve(
    session: &Session,
    name: &str,
    code: Option<String>,
    recognition: Option<Recognition>,
    now: i64,
) -> anyhow::Result<Report> {
    // Only a pending request waits for a code.
    let pending = session
        .request(name)
        .await?
        .filter(|view| view.request.state == DeviceState::Pending);
    let Some(view) = pending else {
        return Ok(render::approved(name, &ApproveOutcome::NoRequest));
    };
    // The request, with the last use of the device it would replace, is always shown: an
    // answer about the last use is never accepted without the last use on the screen.
    let shown = render::request(name, &view);
    // The answer goes with what was shown: if the device is used after this reading, the
    // approval is refused and the new last use is shown.
    let recognition = recognition
        .zip(view.replaces.clone())
        .map(|(answer, shown)| Recognized { answer, shown });
    // On a reconnect the answer about the last use comes before the code.
    if let (Some(last_use), None) = (&view.replaces, &recognition) {
        let mut report =
            render::approved(name, &ApproveOutcome::NeedsRecognition(last_use.clone()));
        report.text.insert_str(0, &shown);
        return Ok(report);
    }
    let (typed, already_printed) = match code {
        Some(code) => (code, false),
        None => {
            print!("{shown}");
            (ask_code()?, true)
        }
    };
    let outcome = session.approve(name, &typed, recognition, now).await?;
    let mut report = render::approved(name, &outcome);
    if !already_printed {
        report.text.insert_str(0, &shown);
    }
    Ok(report)
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let runtime = match tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime,
        Err(error) => {
            eprintln!("arauto-hub: could not start: {error}");
            return ExitCode::FAILURE;
        }
    };
    match runtime.block_on(run(cli.command)) {
        Ok(report) => {
            print!("{}", report.text);
            if report.done {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        Err(error) => {
            eprintln!("arauto-hub: {error:#}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    #[test]
    fn the_command_line_is_well_formed() {
        Cli::command().debug_assert();
    }

    #[test]
    fn the_documented_commands_parse() {
        for line in [
            "arauto-hub init",
            "arauto-hub serve",
            "arauto-hub migrate --i-have-a-backup",
            "arauto-hub admin status",
            "arauto-hub admin hermes add vendas",
            "arauto-hub admin hermes list",
            "arauto-hub admin hermes remove vendas",
            "arauto-hub admin hermes whatsapp vendas",
            "arauto-hub admin hermes whatsapp vendas --takes-orders-on +5511900000001",
            "arauto-hub admin hermes whatsapp vendas --takes-orders-on +5511900000001 --self-chat",
            "arauto-hub admin hermes whatsapp vendas --takes-orders-on +5511900000001 --orders-from +5511900000002 --orders-from +5511900000003",
            "arauto-hub admin hermes whatsapp vendas --orders-from none",
            "arauto-hub admin hermes whatsapp vendas --takes-orders-on none",
            "arauto-hub admin hermes whatsapp vendas --orders-outside-whatsapp",
            "arauto-hub admin hermes whatsapp vendas --takes-orders-on none --orders-outside-whatsapp",
            "arauto-hub admin invite vendas",
            "arauto-hub admin approve vendas",
            "arauto-hub admin approve vendas 123-456",
            "arauto-hub admin approve vendas 123456 --recognized",
            "arauto-hub admin approve vendas 123456 --not-recognized",
            "arauto-hub admin deny vendas",
            "arauto-hub admin revoke vendas",
            "arauto-hub admin alerts",
            "arauto-hub admin alerts --ack 00000000-0000-0000-0000-000000000001",
            "arauto-hub admin audit",
            "arauto-hub admin audit --tail 20",
            "arauto-hub admin engine set --url http://192.0.2.10:3000 --events-url http://hub:9000",
            "arauto-hub admin engine set-key",
            "arauto-hub admin engine new-events-secret",
            "arauto-hub admin engine show",
            "arauto-hub admin engine health",
            "arauto-hub admin engine version",
            "arauto-hub admin number add vendas +5511900000000",
            "arauto-hub admin number list",
            "arauto-hub admin number list --all",
            "arauto-hub admin number pair vendas",
            "arauto-hub admin number pair vendas --code",
            "arauto-hub admin number disconnect vendas",
            "arauto-hub admin number restart vendas",
            "arauto-hub admin number confirm vendas",
            "arauto-hub admin number unpair vendas --erase-engine-history",
            "arauto-hub admin number remove vendas --keep-in-engine",
            "arauto-hub admin number remove vendas --erase-engine-history",
            "arauto-hub admin access grant vendas balcao --scope all --read --send",
            "arauto-hub admin access grant vendas balcao --scope all --read --send --start-chats",
            "arauto-hub admin access grant vendas balcao --scope list",
            "arauto-hub admin access grant vendas balcao --scope list --read --wake",
            "arauto-hub admin access remove vendas balcao",
            "arauto-hub admin access chat vendas balcao +5511900000000 --read",
            "arauto-hub admin access chat vendas balcao 120363012345678901@g.us",
            "arauto-hub admin access chat-remove vendas balcao +5511900000000",
            "arauto-hub admin access list",
            "arauto-hub admin access list vendas",
            "arauto-hub admin access wake-wait vendas balcao 0",
            "arauto-hub admin access wake-wait vendas balcao 10",
            "arauto-hub admin link add vendas suporte",
            "arauto-hub admin link add vendas suporte --wake --both",
            "arauto-hub admin link remove vendas suporte",
            "arauto-hub admin link remove vendas suporte --both",
            "arauto-hub admin link list",
            "arauto-hub admin org show",
            "arauto-hub admin org publish draft.json --version 00",
            "arauto-hub admin panel code",
            "arauto-hub admin database rotate-password",
            "arauto-hub admin check",
            "arauto-hub dev-reset --yes-erase-everything",
        ] {
            let parsed = Cli::try_parse_from(line.split(' '));
            assert!(parsed.is_ok(), "{line}: {:?}", parsed.err());
        }
        for line in [
            "arauto-hub admin approve vendas 123456 --recognized --not-recognized",
            "arauto-hub admin hermes whatsapp vendas --self-chat --orders-from +5511900000002",
            "arauto-hub admin hermes whatsapp vendas --orders-outside-whatsapp --self-chat",
            "arauto-hub admin hermes whatsapp vendas --orders-outside-whatsapp --orders-from +5511900000002",
            "arauto-hub admin hermes whatsapp",
            "arauto-hub admin wake vendas on",
            "arauto-hub admin wake vendas off",
            "arauto-hub admin alerts --ack not-an-id",
            "arauto-hub admin engine set-key s3cr3t-engine-key",
            "arauto-hub admin engine set --url http://192.0.2.10:3000",
            "arauto-hub admin number unpair vendas",
            "arauto-hub admin number remove vendas",
            "arauto-hub admin number remove vendas --keep-in-engine --erase-engine-history",
            "arauto-hub admin",
            "arauto-hub admin access grant vendas balcao --read",
            "arauto-hub admin access grant vendas balcao --scope some --read",
            "arauto-hub admin access remove vendas",
            "arauto-hub admin access chat vendas balcao",
            "arauto-hub admin link add vendas",
            "arauto-hub admin link remove vendas",
            "arauto-hub admin link list vendas",
            "arauto-hub admin link",
            "arauto-hub admin panel",
            "arauto-hub admin panel code abcd-efgh",
            "arauto-hub admin database",
            "arauto-hub admin database rotate-password 0123456789abcdef",
            "arauto-hub admin check now",
        ] {
            assert!(Cli::try_parse_from(line.split(' ')).is_err(), "{line}");
        }
    }

    /// The account a command of the official engine is about, as the command line says it.
    fn account_of(line: &str) -> Option<String> {
        let cli = Cli::try_parse_from(line.split(' ')).unwrap();
        match cli.command {
            Command::Stored(StoredCommand::Admin {
                command:
                    AdminCommand::Installed(InstalledCommand::Whatsapp {
                        command: WhatsappCommand::Official { account, .. },
                    }),
            }) => account,
            other => panic!("{line}: {other:?}"),
        }
    }

    #[test]
    fn the_official_commands_take_an_account_and_manage_accounts() {
        for line in [
            "arauto-hub admin whatsapp official guide",
            "arauto-hub admin whatsapp official --account branch guide",
            "arauto-hub admin whatsapp official guide --account branch",
            "arauto-hub admin whatsapp official --account branch set --app-id 110220330440",
            "arauto-hub admin whatsapp official --account branch set-key",
            "arauto-hub admin whatsapp official --account branch set-app-secret",
            "arauto-hub admin whatsapp official --account branch check",
            "arauto-hub admin whatsapp official --account branch check app",
            "arauto-hub admin whatsapp official --account branch webhook",
            "arauto-hub admin whatsapp official --account branch subscribe-app",
            "arauto-hub admin whatsapp official --account branch tick payment",
            "arauto-hub admin whatsapp official --account branch number add counter --phone +15550100101 --phone-number-id 900800700691",
            "arauto-hub admin whatsapp official number add counter --phone +15550100101 --phone-number-id 900800700691 --account branch",
            "arauto-hub admin whatsapp official account list",
            "arauto-hub admin whatsapp official account add branch",
            "arauto-hub admin whatsapp official account remove branch --erase-keys",
        ] {
            let parsed = Cli::try_parse_from(line.split(' '));
            assert!(parsed.is_ok(), "{line}: {:?}", parsed.err());
        }
        // Without the option the account is the only one, so the command line names none.
        assert_eq!(account_of("arauto-hub admin whatsapp official guide"), None);
        for line in [
            "arauto-hub admin whatsapp official --account branch guide",
            "arauto-hub admin whatsapp official guide --account branch",
            "arauto-hub admin whatsapp official number add counter --phone +15550100101 --phone-number-id 900800700691 --account branch",
        ] {
            assert_eq!(account_of(line).as_deref(), Some("branch"), "{line}");
        }
        for line in [
            // An account is added with a name, and removed only when the keys are said to go.
            "arauto-hub admin whatsapp official account",
            "arauto-hub admin whatsapp official account add",
            "arauto-hub admin whatsapp official account remove branch",
            "arauto-hub admin whatsapp official account remove --erase-keys",
            "arauto-hub admin whatsapp official account list branch",
            "arauto-hub admin whatsapp official --account",
        ] {
            assert!(Cli::try_parse_from(line.split(' ')).is_err(), "{line}");
        }
    }

    /// The command of a line, as the command line says it.
    fn official_of(line: &str) -> (Option<String>, OfficialCommand) {
        let cli = Cli::try_parse_from(line.split(' ')).unwrap();
        match cli.command {
            Command::Stored(StoredCommand::Admin {
                command:
                    AdminCommand::Installed(InstalledCommand::Whatsapp {
                        command: WhatsappCommand::Official { account, command },
                    }),
            }) => (account, command),
            other => panic!("{line}: {other:?}"),
        }
    }

    /// `--account` on a command that does not use it is refused, not ignored; on the ones that
    /// do, and on the three commands of a number (which check it against the number's own
    /// account), it goes on.
    #[test]
    fn the_account_option_is_refused_where_it_is_not_used() {
        for line in [
            "arauto-hub admin whatsapp official --account branch account list",
            "arauto-hub admin whatsapp official --account branch account add outpost",
            "arauto-hub admin whatsapp official --account branch account remove outpost --erase-keys",
        ] {
            let (account, command) = official_of(line);
            let error = refuse_account_option(account.as_deref(), &command).unwrap_err();
            assert!(
                error.to_string().contains("--account does not apply"),
                "{line}: {error}"
            );
        }
        for line in [
            "arauto-hub admin whatsapp official account list",
            "arauto-hub admin whatsapp official account add outpost",
            "arauto-hub admin whatsapp official --account branch guide",
            "arauto-hub admin whatsapp official --account branch number request-code counter",
            "arauto-hub admin whatsapp official number verify-code counter --account branch",
            "arauto-hub admin whatsapp official --account branch number register counter",
            "arauto-hub admin whatsapp official --account branch number add counter --phone +15550100101 --phone-number-id 900800700691",
        ] {
            let (account, command) = official_of(line);
            assert!(
                refuse_account_option(account.as_deref(), &command).is_ok(),
                "{line}"
            );
        }
    }
}

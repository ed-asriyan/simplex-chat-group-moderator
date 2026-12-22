//! The composition root: it makes the components and the glue that joins
//! them, and hands the drivers to the schedule. It is the only code that knows
//! every component, and it decides nothing.

mod glue;
mod schedule;

use std::error::Error;
use std::io::Write;
use std::sync::Arc;

use chrono::Local;
use clap::{Arg, Command};
use env_logger::Builder;
use log::{LevelFilter, info, warn};

use glue::{BotDmOut, DirectEvents, GroupEvents, Late, ModeratorOut, PurgeClock, RestoreClock};

type Err = Box<dyn Error + Send + Sync>;

fn init_logger() {
    Builder::new()
        .format(|buf, record| {
            writeln!(
                buf,
                "{} [{}] - {}",
                Local::now().format("%Y-%m-%dT%H:%M:%S"),
                record.level(),
                record.args()
            )
        })
        .filter(None, LevelFilter::Info)
        .init();
}

/// The operator's OpenAI key (US-E25b), from the environment rather than an
/// argument, so it shows in no process list.
fn openai_key() -> Option<String> {
    let key = std::env::var("OPENAI_API_KEY")
        .ok()
        .map(|key| key.trim().to_string())
        .filter(|key| !key.is_empty());
    if key.is_none() {
        warn!("OPENAI_API_KEY is not set: 'Flagged by OpenAI Omni' will never match");
    }
    key
}

#[tokio::main]
async fn main() -> Result<(), Err> {
    init_logger();

    let args = Command::new("simplex-group-moderator-bot")
        .author("Ed Asriyan")
        .arg(Arg::new("simplex-uri").long("simplex-uri").required(true))
        .arg(Arg::new("display-name").long("display-name").required(true))
        .arg(Arg::new("full-name").long("full-name").required(true))
        .arg(
            Arg::new("short-description")
                .long("short-description")
                .required(true),
        )
        .arg(Arg::new("db-path").long("db-path").required(true))
        .arg(
            Arg::new("webeditor-base-url")
                .long("webeditor-base-url")
                .required(true),
        )
        .get_matches();
    let arg = |name: &str| -> Result<String, Err> {
        args.get_one::<String>(name)
            .cloned()
            .ok_or_else(|| format!("missing --{name}").into())
    };

    let storage = Arc::new(storage::new(&arg("db-path")?).await?);
    let simplex = Arc::new(
        simplex::new(simplex::ports::Config {
            simplex_uri: arg("simplex-uri")?,
            display_name: arg("display-name")?,
            full_name: arg("full-name")?,
            short_description: arg("short-description")?,
        })
        .await?,
    );
    let activity = Arc::new(activity::new());

    let late_bot_dm: Arc<Late<dyn bot_dm::ports::Inbound>> = Arc::new(Late::default());
    let moderator = Arc::new(moderator::new(ModeratorOut {
        bot_dm: late_bot_dm.clone(),
        simplex: simplex.clone(),
        storage,
        activity: activity.clone(),
        ai: Arc::new(ai::new(openai_key())?),
    }));
    let bot_dm = Arc::new(bot_dm::new(
        BotDmOut {
            simplex: simplex.clone(),
            moderator: moderator.clone(),
        },
        arg("webeditor-base-url")?,
    ));
    let dyn_bot_dm: Arc<dyn bot_dm::ports::Inbound> = bot_dm.clone();
    late_bot_dm.set(&dyn_bot_dm);

    info!("Bot initialized.");
    schedule::run(
        DirectEvents {
            simplex: simplex.clone(),
            bot_dm,
        },
        GroupEvents {
            simplex,
            moderator: moderator.clone(),
        },
        RestoreClock { moderator },
        PurgeClock { activity },
    )
    .await
}

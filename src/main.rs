use poise::CreateReply;
use poise::serenity_prelude::{self as serenity};
use std::fs;
use std::{collections::HashMap, env::var};
use tokio::sync::Mutex;
mod meowhandler;
use meowhandler::meow;
mod commands;
use dotenv;

// Types used by all command functions
type Error = Box<dyn std::error::Error + Send + Sync>;
#[allow(unused)]
type Context<'a> = poise::Context<'a, Data, Error>;

#[derive(serde::Serialize, serde::Deserialize)]
struct SavedData {
    // guild id, username, number of meows
    meowslb: HashMap<u64, HashMap<u64, u64>>,
}
// Custom user data passed to all command functions
pub struct Data {
    // guild id, name, number of meows
    meowslb: Mutex<HashMap<u64, HashMap<u64, u64>>>,
}

fn get_meows() -> HashMap<u64, HashMap<u64, u64>> {
    let contents = fs::read_to_string("meows.json").unwrap_or_else(|_| "{}".to_string());
    serde_json::from_str::<SavedData>(&contents)
        .map(|d| d.meowslb)
        .unwrap_or_default()
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();
    dotenv::dotenv().ok();
    let token = var("DISCORD_TOKEN")
        .expect("Missing `DISCORD_TOKEN` env var, see README for more information.");
    let intents = serenity::GatewayIntents::non_privileged()
        | serenity::GatewayIntents::MESSAGE_CONTENT
        | serenity::GatewayIntents::DIRECT_MESSAGES;

    let options = poise::FrameworkOptions {
        on_error: |err| Box::pin(err_handler(err)),
        event_handler: |framework, event| Box::pin(event_handler(framework, event)),
        commands: vec![commands::leaderboard()],
        prefix_options: poise::PrefixFrameworkOptions {
            prefix: Some("?".into()),
            ..Default::default()
        },

        ..Default::default()
    };

    let framework = poise::Framework::builder()
        .setup(move |_ctx, _ready, _framework| {
            Box::pin(async move {
                Ok(Data {
                    meowslb: Mutex::new(get_meows()),
                })
            })
        })
        .options(options)
        .build();

    let client = serenity::ClientBuilder::new(token, intents)
        .framework(framework)
        .await;

    client.unwrap().start().await.unwrap();
}

async fn err_handler(error: poise::FrameworkError<'_, Data, Error>) {
    match error {
        poise::FrameworkError::Command { error, ctx, .. } => {
            println!(
                "s-ssomething happened while executing the last command, {} >_<;;\n${}",
                ctx.command().name,
                error
            );
            let reply = CreateReply::default().reply(true).ephemeral(true).content(
                "s-something bad happened while executing that command,,, >_<;; awawawa..",
            );
            let _ = ctx.send(reply).await;
        }
        _ => {
            let _ = poise::builtins::on_error(error).await;
        }
    }
}

async fn event_handler(
    framework: poise::FrameworkContext<'_, Data, Error>,
    event: &serenity::FullEvent,
) -> Result<(), Error> {
    let data = framework.user_data;
    let ctx = framework.serenity_context;

    match event {
        serenity::FullEvent::Ready { data_about_bot, .. } => {
            println!(
                "poke poke,, logged in on {} >w< nya~?",
                data_about_bot.user.name
            );
            let commands = &framework.options().commands;
            let create_commands = poise::builtins::create_application_commands(commands);

            serenity::Command::set_global_commands(ctx, create_commands).await?;
        }
        serenity::FullEvent::Message { new_message } => {
            if new_message.author.bot {
                return Ok(());
            }
            println!("{:#?}", new_message.content);
            // wife :3
            match new_message.guild_id {
                Some(_) => {
                    if (new_message
                        .content
                        .to_lowercase()
                        .starts_with("<@1485069825473515610> i love y")
                        || new_message
                            .content
                            .to_lowercase()
                            .starts_with("<@1485069825473515610> i love u"))
                    {
                        if (new_message.author.id.get() == 1066070647937175723) {
                            new_message
                                .reply(ctx, "i-i.. i love you too mayow >.<;;;;")
                                .await?;
                        } else {
                            new_message
                                .reply(ctx, "i love you too,, but not as much as may >_<!!,,")
                                .await?;
                        }
                    }
                }
                None => {
                    if (new_message.content.to_lowercase().starts_with("i love y")
                        || new_message.content.to_lowercase().starts_with("i love u"))
                    {
                        if (new_message.author.id.get() == 1066070647937175723) {
                            new_message
                                .reply(ctx, "i-i.. i love you too mayow >.<;;;;")
                                .await?;
                        } else {
                            new_message
                                .reply(ctx, "i love you too,, but not as much as may >_<!!,,")
                                .await?;
                        }
                    }
                }
            }
            if (new_message
                .content
                .to_lowercase()
                .starts_with("<@1485069825473515610> i love y")
                || new_message
                    .content
                    .to_lowercase()
                    .starts_with("<@1485069825473515610> i love u"))
            {
                if (new_message.author.id.get() == 1066070647937175723) {
                    new_message
                        .reply(ctx, "i-i.. i love you too mayow >.<;;;;")
                        .await?;
                } else {
                    new_message
                        .reply(ctx, "i love you too,, but not as much as may >_<!!,,")
                        .await?;
                }
            }

            let response = meow::meow_handler(&new_message.content);
            if let Some(response) = response {
                if meow::is_meow(&new_message.content) {
                    match new_message.guild_id {
                        Some(guild_id) => {
                            let snapshot = {
                                let mut lb = data.meowslb.lock().await;
                                let guild_lb = lb.entry(guild_id.get()).or_default();
                                let count =
                                    guild_lb.entry(new_message.author.id.get()).or_insert(0);
                                *count += 1;
                                lb.clone()
                            };
                            fs::write(
                                "meows.json",
                                serde_json::to_string_pretty(&SavedData { meowslb: snapshot })?,
                            )?;
                        }
                        None => {}
                    }
                }
                new_message.reply(ctx, response).await?;
            }
        }
        _ => {}
    }
    Ok(())
}

use poise::CreateReply;
use poise::serenity_prelude::{CreateEmbed, UserId};

use crate::{Context, Error};
use std::env::var;

#[poise::command(slash_command, prefix_command)]
pub async fn leaderboard(ctx: Context<'_>) -> Result<(), Error> {
    let data = &*ctx.data().meowslb.lock().await;
    if !ctx.guild_id().is_some() {
        ctx.reply("bwaa u cant view the leaderboard in dms,,, >.<")
            .await?;
        return Ok(());
    }
    let id = ctx.guild_id().unwrap().get();
    let servermeows = data.get(&id);
    match servermeows {
        None => {
            ctx.reply("guys,, you gotta step up your meowing game >_<!! there's no tracked meows in the current server,,").await?;
        }
        Some(servermeows) => {
            let default_color: String =
                var("EMBED_COLOR").unwrap_or_else(|_| "#7D6D78".to_string());

            let mut fields = Vec::new();
            let mut leaderboard: Vec<(&u64, &u64)> = servermeows.iter().collect();
            leaderboard.sort_by(|a, b| b.1.cmp(a.1));
            for (i, (user_id, count)) in leaderboard.iter().take(10).enumerate() {
                let username = UserId::new(**user_id).to_user(ctx).await?.name;
                fields.push((
                    format!("#{} | {}", i + 1, username),
                    format!("{} meows", count),
                    false,
                ));
            }
            let embed = CreateEmbed::new()
                            .title("meow leaderboard:")
                            .color(
                                u32::from_str_radix(&default_color.trim_start_matches('#'), 16)
                                    .unwrap_or(0x7D6D78),
                            )
                            .thumbnail("https://cdn.discordapp.com/avatars/1340778139886031008/56508c96af2eb1afa323d3b87e3e7f1d")
                            .fields(fields)
                            .clone();
            let reply = CreateReply::new().embed(embed).reply(true);
            ctx.send(reply).await?;
        }
    }
    Ok(())
}

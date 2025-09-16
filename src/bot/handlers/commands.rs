use teloxide::{prelude::*, utils::command::BotCommands};

use crate::{api::proxy::ApiClient, bot::{filters, router::{AppDialogue, HandlerResult}, states::AppState}, utils::db::Db};

#[derive(BotCommands, Clone)]
#[command(rename_rule="lowercase", description="Доступные команды:")]
pub enum Command {
        #[command(description="Старт")]
        Start,
        #[command(description="Помощь")]
        Help,
}

pub fn router() -> teloxide::dispatching::UpdateHandler<anyhow::Error> {
        use teloxide::dispatching::UpdateFilterExt;

        dptree::entry().branch(
                Update::filter_message()
                        .filter_command::<Command>()
                        .filter(filters::private_chat_msg)
                        .branch(dptree::case![Command::Start].endpoint(command_start))
                        .branch(dptree::case![Command::Help].endpoint(command_help)),
                        
        )

        }

async fn command_help(bot: Bot, msg: Message) -> HandlerResult {
        bot.send_message(
                msg.chat.id,
                Command::descriptions().to_string(),
        )
        .await?;

        Ok(())
}

async fn command_start(bot: Bot, msg: Message, dialogue: AppDialogue, db: Db, api: ApiClient) -> HandlerResult {
        let id = msg.from.clone().map(|u| u.id.0 as i64).unwrap_or_default();
        
        if db.select_user_by_id(id).await?.is_none() {
                dialogue.update(AppState::EditingToken).await?;
                bot.send_message(
                        msg.chat.id,
                        "Введите токен Proxy6 API"
                )
                .await?;
        }
        else {
                let api_token = db.select_token_by_user_id(id).await?.unwrap_or_default();
                match api.get_api_connection(&api_token).await {
                        Ok(resp) => {
                                bot.send_message(msg.chat.id, format!(
                                        "Пользователь: {}\nБаланс: {} {}\n",
                                        resp.1.unwrap_or_default(),
                                        resp.2.unwrap_or_default(),
                                        resp.3.unwrap_or_default(),
                                )).await?;
                        },
                        Err(e) => {
                                bot.send_message(msg.chat.id, format!(
                                        "{e}",
                                )).await?;
                        }
                }       
        }

        Ok(())
}
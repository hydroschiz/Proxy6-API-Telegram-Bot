use teloxide::prelude::*;

use crate::{bot::{router::{AppDialogue, HandlerResult}, states::AppState}, utils::db::Db};

pub fn router() -> teloxide::dispatching::UpdateHandler<anyhow::Error> {
        use teloxide::dispatching::UpdateFilterExt;

        dptree::entry().branch(
                Update::filter_message().branch(
                        dptree::filter_map(|state: AppState| match state {
                                AppState::EditingToken => Some(()),
                                _ => None,
                        })
                        .endpoint(on_token_message)
                ),
        )
}

async fn on_token_message(
        bot: Bot,
        msg: Message,
        dialogue: AppDialogue,
        db: Db,
) -> HandlerResult {
        let Some(token) = msg.text() else {
                bot.send_message(msg.chat.id, "Отправьте текстовое сообщение с токеном").await?;
                return Ok(());
        };

        if !validate_token(token).await {
                bot.send_message(msg.chat.id, "Неверный или недействительный токен. Отправьте текстовое сообщение с токеном").await?;
                return Ok(());
        };

        let id = msg.from.clone().map(|u| u.id.0 as i64).unwrap_or_default();
        let username = msg.from.clone().and_then(|u| u.username.clone());

        if db.select_user_by_id(id).await?.is_none() {
                db.add_user(id, username.as_deref(), Some(token)).await?;
        }
        else {
                db.update_user_token(id, Some(token)).await?;
        }
       
        dialogue.reset().await?;
        bot.send_message(msg.chat.id, "Токен сохранен").await?;
        Ok(())
}

async fn validate_token(token: &str) -> bool {
        token.trim().len() >= 10
}
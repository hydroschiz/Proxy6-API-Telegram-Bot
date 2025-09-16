use teloxide::dispatching::dialogue::InMemStorage;
use teloxide::prelude::*;
use teloxide::dispatching::UpdateHandler;

use crate::bot::states::AppState;
use crate::utils::db::Db;
use crate::api::proxy::ApiClient;

use super::handlers;
// use super::filters;

pub type AppDialogue = Dialogue<AppState, InMemStorage<AppState>>;
pub type HandlerResult = Result<(), anyhow::Error>;

pub async fn build_deps() -> anyhow::Result<DependencyMap> {
        let config = crate::config::Config::from_env();
        let storage = InMemStorage::<AppState>::new();
        let db = Db::new(&config.database_url).await?;
        let api_client = ApiClient::new(&config.api_base_url)?;

        Ok(dptree::deps![config, storage, db, api_client])
}

pub fn schema() -> UpdateHandler<anyhow::Error> {
        use teloxide::dispatching::UpdateFilterExt;

        let messages = Update::filter_message()
                .enter_dialogue::<Message, InMemStorage<AppState>, AppState>()
                .branch(handlers::commands::router())
                .branch(handlers::token::router());
                // .branch(handlers::text::router());

        // let callbacks = Update::filter_callback_query()
        //         .branch(handlers::callbacks::router());

        dptree::entry()
                .branch(messages)
                // .branch(callbacks)
}
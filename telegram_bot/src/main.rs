use teloxide::{prelude::*, utils::command::BotCommands};
use std::env;

#[tokio::main]
async fn main() {
    pretty_env_logger::init();
    log::info!("Starting command bot...!");
    //let token = String::from("8376293484:AAGjyqDOwx5pdA_95RnnjBkzcTtP_c0DLgU");
    let token = env::var("TELEGRAM_TOKEN").expect("Expected a token in .env");
    //println!("Token {}", token);
    let bot = Bot::new(token);

    /*teloxide::repl(bot, |bot: Bot, msg: Message| async move {
        bot.send_dice(msg.chat.id).await?;
        Ok(())
    })
    .await;*/
    Command::repl(bot, answer).await;
}

#[derive(BotCommands, Clone)]
#[command(rename_rule="lowercase", description="These commands are supported")]
enum Command {
    #[command(description="display this text.")]
    Help,
    #[command(description="handle a username")]
    Username(String),
    #[command(description="handle a username and an age", parse_with="split")]
    UsernameAndAge { username: String, age: u8 }
}

async fn answer(bot: Bot, msg: Message, cmd: Command) -> ResponseResult<()> {
    match cmd {
        Command::Help => bot.send_message(msg.chat.id, Command::descriptions().to_string()).await?,
        Command::Username(username) => {
            bot.send_message(msg.chat.id, format!("Your username is @{username}.")).await?
        }
        Command::UsernameAndAge{ username, age } => {
            bot.send_message(msg.chat.id, format!("Your username is @{username} and age is {age}.")).await?
        }
    };
    Ok(())
}

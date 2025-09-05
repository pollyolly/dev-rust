## Telegram Bot Token
### Environment Variable (.env)
Create .env file to add Telegram Token
```
$cd telegram_bot
$touch .env
```
.env
```
TELEGRAM_TOKEN=
```
### Tutorial
```
1. Go to Telegram
2. Create your Telegram
3. Search the @BotFather
4. Open the @BotFather and create your bot using the @BotFather
5. Create your bot
6. Copy the Token to be used in your program
```
### Resource

[Teloxide](https://github.com/teloxide/teloxide/tree/master)

[Create Discord and Telegram Bot](https://medium.com/@johnmark_76235/create-discord-and-telegram-bot-1ff68e7c8085)

### Troubleshoot

[Cannot get the TELOXIDE_TOKEN env variable](https://github.com/teloxide/teloxide/discussions/392)

```
Set in the ~/.zshrc the TOKEN by adding

export TELEGRAM_TOKEN=mytoken

$source ~/.zshrc

Then remove the Token in ~/.zshrcafter it work or detected by the env::var("TELEGRAM_TOKEN")
```

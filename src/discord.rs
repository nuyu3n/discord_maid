use poise::serenity_prelude as serenity;

// Poiseが共有するデータ構造（今回は空でOK）
pub struct Data {}
type Error = Box<dyn std::error::Error + Send + Sync>;
type Context<'a> = poise::Context<'a, Data, Error>;

/// メイドAIとチャットするスラッシュコマンド
#[poise::command(slash_command)]
async fn b(
    ctx: Context<'_>,
    #[description = "メイドへのメッセージなのです！"] message: String,
) -> Result<(), Error> {
    ctx.defer().await?; // AIの思考時間を稼ぐために保留状態にする

    // 既存のAIロジック（src/ai.rs）を呼び出す
    let reply = match crate::ai::ask_maid(message).await {
        Ok(text) => text,
        Err(e) => format!("エラーが起きたのです...: {}", e),
    };

    ctx.say(reply).await?;
    Ok(())
}

/// Discord Bot をバックグラウンドで起動するメイン関数
pub async fn start_bot(token: String) {
    let framework = poise::Framework::builder()
        .options(poise::FrameworkOptions {
            commands: vec![b()], // コマンドを登録
            ..Default::default()
        })
        .setup(|ctx, _ready, framework| {
            Box::pin(async move {
                // スラッシュコマンドをグローバルに登録
                poise::builtins::register_globally(ctx, &framework.options().commands).await?;
                println!("Discord Bot が正常にオンラインになったのです！");
                Ok(Data {})
            })
        })
        .build();

    let client = serenity::ClientBuilder::new(token, serenity::GatewayIntents::non_privileged())
        .framework(framework)
        .await;

    if let Ok(mut cl) = client {
        if let Err(e) = cl.start().await {
            eprintln!("Discord Botの実行中にエラーが発生したのです: {:?}", e);
        }
    } else {
        eprintln!("Discord クライアントの作成に失敗したのです。");
    }
}

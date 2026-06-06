mod ai;
mod discord; // 追加
mod gui;

use eframe::egui;

#[tokio::main]
async fn main() -> Result<(), eframe::Error> {
    // 1. 環境変数のロードとトークンの取得
    dotenvy::dotenv().ok();
    let discord_token =
        std::env::var("DISCORD_TOKEN").expect("環境変数 'DISCORD_TOKEN' が設定されていません。");

    // 2. Discord Bot をバックグラウンドタスク（非同期スレッド）として起動
    // これによりGUIの起動を邪魔せずに裏でBotが動き続けます
    tokio::spawn(async move {
        discord::start_bot(discord_token).await;
    });

    // 3. メインスレッドで Manager GUI を起動
    let ai_settings = ai::load_ai_settings();
    println!(
        "Manager GUI を起動します。使用モデル: {}",
        ai_settings.model
    );

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([500.0, 400.0])
            .with_resizable(true),
        ..Default::default()
    };

    eframe::run_native(
        "Maid AI Manager",
        options,
        Box::new(|cc| Box::new(gui::MaidApp::new(cc))),
    )
}

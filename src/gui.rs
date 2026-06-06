use eframe::egui;
use std::sync::mpsc::{Receiver, Sender, channel};

pub struct MaidApp {
    user_input: String,
    maid_reply: String,
    is_thinking: bool,
    tx: Sender<String>,
    rx: Receiver<String>,
}

impl MaidApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let (tx, rx) = channel();

        // ────── ここから日本語フォントの設定 ──────
        let mut fonts = egui::FontDefinitions::default();

        // Windowsのシステムフォント（MSゴシック）を読み込む
        if let Ok(font_data) = std::fs::read("C:\\Windows\\Fonts\\msgothic.ttc") {
            fonts
                .font_data
                .insert("msgothic".to_owned(), egui::FontData::from_owned(font_data));

            // 通常のテキストと等幅フォントの両方の最優先にMSゴシックを設定
            fonts
                .families
                .get_mut(&egui::FontFamily::Proportional)
                .unwrap()
                .insert(0, "msgothic".to_owned());
            fonts
                .families
                .get_mut(&egui::FontFamily::Monospace)
                .unwrap()
                .insert(0, "msgothic".to_owned());

            // eguiコンテキストにフォントを適用
            cc.egui_ctx.set_fonts(fonts);
        }
        // ──────────────────────────────────────────

        Self {
            user_input: String::new(),
            maid_reply: String::from("御用を伺うのです！"),
            is_thinking: false,
            tx,
            rx,
        }
    }
}

impl eframe::App for MaidApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // バックグラウンドからAIの返答が届いているかチェック
        if let Ok(reply) = self.rx.try_recv() {
            self.maid_reply = reply;
            self.is_thinking = false;
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("メイドAI 管理マネージャ");
            ui.separator();

            // メイドの返答表示エリア
            ui.label("【メイドの返答】");
            egui::ScrollArea::vertical()
                .max_height(200.0)
                .show(ui, |ui| {
                    ui.colored_label(egui::Color32::from_rgb(255, 105, 180), &self.maid_reply);
                });

            ui.separator();

            // ユーザー入力エリア
            ui.horizontal(|ui| {
                ui.label("メッセージ: ");
                let text_edit = ui.add_enabled(
                    !self.is_thinking,
                    egui::TextEdit::singleline(&mut self.user_input),
                );

                if text_edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    // Enterキーでも送信できるようにする
                }
            });

            ui.add_space(10.0);

            // 送信ボタンの制御
            if self.is_thinking {
                ui.spinner();
                ui.label("思考中なのです...");
            } else {
                if ui.button("メッセージを送信").clicked() && !self.user_input.is_empty() {
                    self.is_thinking = true;
                    let input_text = self.user_input.clone();
                    self.user_input.clear();

                    let tx_clone = self.tx.clone();
                    let ctx_clone = ctx.clone();

                    // 非同期でOllamaロジックを走らせる（GUIスレッドをブロックしない）
                    tokio::spawn(async move {
                        let reply = match crate::ai::ask_maid(input_text).await {
                            Ok(text) => text,
                            Err(e) => format!("エラーが起きたのです...: {}", e),
                        };
                        let _ = tx_clone.send(reply);
                        ctx_clone.request_repaint(); // GUI画面を再描画させる
                    });
                }
            }
        });
    }
}

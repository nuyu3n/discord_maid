use ollama_rs::Ollama;
use ollama_rs::generation::chat::ChatMessage;
use ollama_rs::generation::chat::request::ChatMessageRequest;
use serde::Deserialize;
use std::fs;

#[derive(Deserialize, Debug, Clone)]
pub struct AiSettings {
    pub model: String,
    pub system_instruction: String,
}

#[derive(Deserialize, Debug, Clone)]
pub struct GeneralSettings {
    pub voice_settings: VoiceSettings,
    pub weather_settings: WeatherSettings,
}

#[derive(Deserialize, Debug, Clone)]
pub struct VoiceSettings {
    pub speaker_id: u32,
}

#[derive(Deserialize, Debug, Clone)]
pub struct WeatherSettings {
    pub city_id: String,
}

pub fn load_ai_settings() -> AiSettings {
    let content =
        fs::read_to_string("config/ai_settings.toml").expect("Failed to read ai_settings.toml");
    toml::from_str(&content).expect("Failed to parse ai_settings.toml")
}

pub fn load_general_settings() -> GeneralSettings {
    let content = fs::read_to_string("config/general_settings.toml")
        .expect("Failed to read general_settings.toml");
    toml::from_str(&content).expect("Failed to parse general_settings.toml")
}

/// Ollamaにメッセージを送信して返答を受け取る関数
pub async fn ask_maid(user_message: String) -> Result<String, Box<dyn std::error::Error>> {
    let ai_settings = load_ai_settings();
    let ollama = Ollama::default();

    let messages = vec![
        ChatMessage::system(ai_settings.system_instruction),
        ChatMessage::user(user_message),
    ];

    let res = ollama
        .send_chat_messages(ChatMessageRequest::new(ai_settings.model, messages))
        .await?;

    Ok(res.message.content)
}

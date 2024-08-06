use serde::{Deserialize, Serialize};



#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct UserConfig {
    pub doctor_id: String,
    pub name: String,
    pub email: String,
    pub profesion: String,
    pub windows_to_capture: Vec<String>,
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct AuthState {
    pub is_authenticated: bool,
    pub user_config: Option<UserConfig>,
}

impl Default for AuthState {
    fn default() -> Self {
        Self {
            is_authenticated: false,
            user_config: None,
        }
    }
}

#[derive(Serialize, Deserialize, Debug)]
pub struct _OcrResult {
    id_token: String,
    result_key: String,
}

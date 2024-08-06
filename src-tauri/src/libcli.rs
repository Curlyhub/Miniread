use crate::models::{AuthState, UserConfig};
use crate::AppState;
use std::sync::mpsc::{self, Receiver, Sender};
use tauri::command;

/*** All commands are defined in this file:
   * - start_periodic_screenshots
   * - stop_periodic_screenshots

* ***/

// Learn more about Tauri commands at https://tauri.app/v1/guides/features/command
#[tauri::command]
pub fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}


#[tauri::command]
pub async fn get_client_id(state: tauri::State<'_, AppState>) -> Result<String, String> {
    let agent = state.agent.clone();
    let mut ag  = agent.lock().await;
    let client_id = ag.get_token_id();
    Ok(client_id)
}


#[command]
pub async fn start_periodic_screenshots(
    state: tauri::State<'_, AppState>,
) -> Result<String, String> {
    let (tx, rx): (Sender<()>, Receiver<()>) = mpsc::channel();
    state.set_sender(tx).await;
    println!("Esto llega");
    let agent = state.agent.clone();

    tokio::spawn(async move {
        loop {
            if rx.try_recv().is_ok() {
                break;
            }
            let mut ag = agent.lock().await;
            ag.set_status(true);
            if let Err(e) = ag.run().await {
                println!("Error capturing screenshot: {}", e);
            }
            println!("Esto llega...");
            tokio::time::sleep(tokio::time::Duration::from_secs(5)).await;
        }
    });

    Ok("Started periodic screenshots".to_string())
}

#[command]
pub async fn stop_periodic_screenshots(
    state: tauri::State<'_, AppState>,
) -> Result<String, String> {
    if let Some(sender) = state.get_sender().await {
        sender.send(()).map_err(|e| e.to_string())?;
        state.clear_sender().await;
        return Ok("Stopped periodic screenshots".to_string());
    }

    Err("No active screenshot process found".to_string())
}

#[tauri::command]
pub async fn sign_up(
    state: tauri::State<'_, AppState>,
    doctor_id: String,
    name: String,
    email: String,
    profesion: String,
    _password: String,
) -> Result<(), String> {
    // Here you would typically hash the password and store the user in a database
    // For this example, we'll just create a UserConfig and store it in memory
    let config = UserConfig {
        doctor_id,
        name,
        email,
        profesion,
        windows_to_capture: vec![],
    };
    let auth_state = AuthState {
        is_authenticated: true,
        user_config: Some(config),
    };
    state.set_auth_state(auth_state).await;
    Ok(())
}

#[tauri::command]
pub async fn login(
    state: tauri::State<'_, AppState>,
    email: String,
    _password: String,
) -> Result<(), String> {
    // Here you would typically verify the credentials against a database
    // For this example, we'll just check if a user with this email exists
    let auth_state = state.get_auth_state().await;
    if let Some(config) = auth_state.user_config {
        if config.email == email {
            state
                .set_auth_state(AuthState {
                    is_authenticated: true,
                    user_config: Some(config),
                })
                .await;
            return Ok(());
        }
    }
    Err("Invalid credentials".to_string())
}

#[tauri::command]
pub async fn logout(state: tauri::State<'_, AppState>) -> Result<(), String> {
    state.set_auth_state(AuthState::default()).await;
    Ok(())
}

#[tauri::command]
pub async fn get_user_config(
    state: tauri::State<'_, AppState>,
) -> Result<Option<UserConfig>, String> {
    let auth_state = state.get_auth_state().await;
    Ok(auth_state.user_config)
}

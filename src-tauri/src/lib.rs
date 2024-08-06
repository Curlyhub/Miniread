mod libcli;
mod models;

use crate::models::AuthState;
use base64::encode;
use redis::Commands;
use std::error::Error;
use std::io::Cursor;
use std::sync::mpsc::Sender;
use std::sync::Arc;
use tokio::sync::Mutex;
use xcap::Monitor;
use uuid::Uuid;


use libcli::{
    get_user_config, greet, login, logout, sign_up, start_periodic_screenshots,
    stop_periodic_screenshots,get_client_id,
};
use tauri::{
    menu::{MenuBuilder, MenuItemBuilder},
    tray::TrayIconBuilder,
    Manager,
};

const _CHANNEL_IN: &str = "image-processing-channel";
const _CHANNEL_OUT: &str = "alterimage";
const _USER: &str = "default";
const _ADDRESS: &str = "127.0.0.1";

#[derive(Clone)]
pub struct Agent {
    pub id_token: String,
    pub is_maximized: bool,
    pub db: redis::Client,
}

impl Agent {
    pub fn new(token: &str) -> Self {
        let id_token = format!("{}-{}", _USER, token);
        let redis_connection = format!("redis://{}/", _ADDRESS);
        let db = redis::Client::open(redis_connection).unwrap();
        Self {
            id_token,
            is_maximized: false,
            db,
        }
    }

    pub fn set_status(&mut self, is_maximized: bool) {
        self.is_maximized = is_maximized;
    }

    pub fn get_token_id(&mut self) -> String{
        self.id_token.clone()
    }

    pub async fn run(&self) -> Result<(), Box<dyn Error>> {
        println!("Esto llega");
         {
            let mut con = self.db.get_connection()?;
            let monitors = Monitor::all().unwrap();
            let mut buffer: Vec<u8> = Vec::new();
            for monitor in monitors {
                let image = monitor.capture_image().unwrap();
                image
                    .write_to(&mut Cursor::new(&mut buffer), xcap::image::ImageFormat::Png)
                    .expect("Couldn't write image to bytes.");
                println!("Captured image of monitor: {}", self.id_token);
                break;
            }
            let encoded_image = encode(&buffer);
            // Save encoded image to redis db
            let _: () = con.set(&self.id_token, encoded_image)?;
            println!("Saved image to redis db");
            // Publish a message to the image_processing_channel
            let _: () = con.publish(_CHANNEL_IN, &self.id_token)?;
            println!("Published message to image_processing_channel with id: {}", self.id_token);
        }
        Ok(())
    }
}

#[derive(Clone)]
pub struct AppState {
    pub agent: Arc<Mutex<Agent>>,
    pub sender: Arc<Mutex<Option<Sender<()>>>>,
    pub auth_state: Arc<Mutex<AuthState>>,
}

impl AppState {
    pub fn new(agent: Agent) -> Self {
        AppState {
            agent: Arc::new(Mutex::new(agent)),
            sender: Arc::new(Mutex::new(None)),
            auth_state: Arc::new(Mutex::new(AuthState::default())),
        }
    }

    pub async fn set_sender(&self, sender: Sender<()>) {
        let mut guard = self.sender.lock().await;
        *guard = Some(sender);
    }

    pub async fn clear_sender(&self) {
        let mut guard = self.sender.lock().await;
        *guard = None;
    }

    pub async fn get_sender(&self) -> Option<Sender<()>> {
        let guard = self.sender.lock().await;
        guard.clone()
    }

    pub async fn set_auth_state(&self, state: AuthState) {
        let mut guard = self.auth_state.lock().await;
        *guard = state;
    }

    pub async fn get_auth_state(&self) -> AuthState {
        let guard = self.auth_state.lock().await;
        guard.clone()
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let client_id = Uuid::new_v4().to_string();
    let agent = Agent::new(&client_id);
    let app_state = AppState::new(agent.clone());
 
    

    tauri::Builder::default()
        .plugin(tauri_plugin_websocket::init())
        .manage(app_state.clone())
        .setup(move |app| {
            let handle = app.handle().clone();
            let handle_ext = app.handle().clone();
            let quit = MenuItemBuilder::new("Quit").id("quit").build(app).unwrap();
            let hide = MenuItemBuilder::new("Hide").id("hide").build(app).unwrap();
            let show = MenuItemBuilder::new("Sign in / Log in")
                .id("show")
                .build(app)
                .unwrap();
            // we could opt handle an error case better than calling unwrap
            let menu = MenuBuilder::new(app)
                .items(&[&quit, &hide, &show])
                .build()
                .unwrap();
            let app_state_clone = app_state.clone();
            let _ = TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .menu(&menu)
                .on_menu_event(move |app, event| match event.id().as_ref() {
                    "quit" => {
                        let ag = app_state_clone.agent.clone();
                        let app_handle = handle.clone();
                        tauri::async_runtime::spawn(async move {
                            ag.lock().await.set_status(false);
                            let result = stop_periodic_screenshots(app_handle.state()).await;
                            if let Err(e) = result {
                                eprintln!("Failed to start periodic screenshots: {}", e);
                            }
                        });
                        let window = app.get_webview_window("main").unwrap();
                        window.close().unwrap();
                        app.exit(0);
                    }
                    "hide" => {
                        let ag = app_state_clone.agent.clone();
                        let app_handle = handle.clone();
                        tauri::async_runtime::spawn(async move {
                            ag.lock().await.set_status(true);
                            let result = start_periodic_screenshots(app_handle.state()).await;
                            if let Err(e) = result {
                                eprintln!("Failed to start periodic screenshots: {}", e);
                            }
                        });
                        let window = app.get_webview_window("main").unwrap();
                        window.hide().unwrap();
                    }
                    "show" => {
                        let ag = app_state_clone.agent.clone();
                        let app_handle = handle.clone();
                        tauri::async_runtime::spawn(async move {
                            ag.lock().await.set_status(false);
                            let result = stop_periodic_screenshots(app_handle.state()).await;
                            if let Err(e) = result {
                                eprintln!("Failed to start periodic screenshots: {}", e);
                            }
                        });
                        let window = app.get_webview_window("main").unwrap();
                        let _ = show.set_text("Dashboard");
                        window.show().unwrap();
                    }
                    _ => {}
                })
                .build(app);

            let app_handle = handle_ext.clone();
            tauri::async_runtime::spawn(async move {
                let result = start_periodic_screenshots(app_handle.state()).await;
                if let Err(e) = result {
                    eprintln!("Failed to start periodic screenshots: {}", e);
                }
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            greet,
            get_client_id,
            start_periodic_screenshots,
            stop_periodic_screenshots,
            sign_up,
            login,
            logout,
            get_user_config
        ])
        .on_window_event(|window, event| match event {
            tauri::WindowEvent::CloseRequested { api, .. } => {
                api.prevent_close();
                window.hide().unwrap();
            }
            _ => {}
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");

    // tauri::Builder::default()
    //     .plugin(tauri_plugin_shell::init())
    //     .invoke_handler(tauri::generate_handler![greet])
    //     .run(tauri::generate_context!())
    //     .expect("error while running tauri application");
}

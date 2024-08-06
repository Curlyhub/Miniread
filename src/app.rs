use leptos::leptos_dom::ev::SubmitEvent;
use leptos::*;
use leptos_router::*;
use crate::components::{starter_page::*, login::*, register::*, dashboard::*, blank_page::*};
use serde::{Deserialize, Serialize};
use serde_wasm_bindgen::to_value;
use wasm_bindgen::prelude::*;

use gloo_storage::{LocalStorage, Storage};
use crate::api_user;
use crate::models::auth_model::UserInfo;
//use crate::api_user::AuthorizedApi;

const DEFAULT_API_URL: &str = "http://localhost:8073/api";//"http://auth.axentiva.com/api";
const API_TOKEN_STORAGE_KEY: &str = "api-token";

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "core"])]
    async fn invoke(cmd: &str, args: JsValue) -> JsValue;
}

#[derive(Serialize, Deserialize)]
struct GreetArgs<'a> {
    name: &'a str,
}


#[component]
pub fn App() -> impl IntoView {

    let authorized_api = create_rw_signal(None::<api_user::AuthorizedApi>);
    let _logged_in = Signal::derive(move || authorized_api.get().is_some());
    let user_info = create_rw_signal(None::<UserInfo>);

    let _unauthorized_api = api_user::UnauthorizedApi::new(DEFAULT_API_URL);

    let logout  = create_action(move |_| async move {
        match authorized_api.get_untracked(){
            Some(api) => match api.logout().await {
                Ok(_) => {
                    user_info.update(|i| *i = None);
                    authorized_api.update(|a| *a = None);
                    let navigate = use_navigate();
                    navigate("/", Default::default());
                }
                Err(err) => {
                    log::error!("Unable to logout: {err}")
                }
            },
            None => {
                log::error!("Unable to logout user: not logged in")
            }
        }
    });

    let fetch_user_info = create_action(move |_| async move {
        match authorized_api.get_untracked() {
            Some(api) => match api.user_info().await {
                Ok(info) => {
                    user_info.update(|i| *i = Some(info));
                }
                Err(err) => {
                    log::error!("Unable to fetch user info: {err}")
                }
            },
            None => {
                log::error!("Unable to fetch user info: not logged in")
            }
        }
    });

    let _on_logout: leptos::Callback<()> = leptos::Callback::new(move |_| {logout.dispatch(()); });
    let (name, _set_name) = create_signal(String::new());
    let (_greet_msg, set_greet_msg) = create_signal(String::new());

    if let Ok(token) = LocalStorage::get(API_TOKEN_STORAGE_KEY) {
        let api = api_user::AuthorizedApi::new(DEFAULT_API_URL, token);
        authorized_api.update(|a| *a = Some(api));
        fetch_user_info.dispatch(());
    }

    create_isomorphic_effect(move |_| {
        match authorized_api.get() {
            Some(api) => {
                LocalStorage::set(API_TOKEN_STORAGE_KEY, api.token())
                    .expect("LocalStorage::set");
                fetch_user_info.dispatch(());
                log::info!("fetching medical info");
            }
            None => {
                LocalStorage::delete(API_TOKEN_STORAGE_KEY);
            }
        }
    });
    

    // let update_name = move |ev| {
    //     let v = event_target_value(&ev);
    //     set_name.set(v);
    // };

    let _greet = move |ev: SubmitEvent| {
        ev.prevent_default();
        spawn_local(async move {
            let name = name.get_untracked();
            if name.is_empty() {
                return;
            }

            let args = to_value(&GreetArgs { name: &name }).unwrap();
            // Learn more about Tauri commands at https://tauri.app/v1/guides/features/command
            let new_msg = invoke("greet", args).await.as_string().unwrap();
            set_greet_msg.set(new_msg);
        });
    };
    view! {
        <Router>
            <div id="main-content" class="relative w-full max-w-screen-2xl mx-auto h-full overflow-y-auto bg-gray-50 dark:bg-gray-900">
            <main>
                <Routes>
                    <Route path="/" view=StarterPage/>
                    <Route path="/login" view=Login/>
                    <Route path="/register" view=Register/>
                    <Route path="/dashboard" view=Dashboard/>
                    <Route path="/blank" view=BlankPage/>
                </Routes>
            </main>
            </div>
        </Router>
    }
}


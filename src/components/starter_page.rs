use ev::MouseEvent;
use leptos::*;
//use leptos_router::*;
use wasm_bindgen::prelude::*;

use leptos_use::{
    core::ConnectionReadyState, use_websocket,UseWebsocketReturn,
};

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "core"])]
    async fn invoke(cmd: &str, args: JsValue) -> JsValue;
}


#[component]
pub fn StarterPage() -> impl IntoView {

    let (client_id, set_client_id) = create_signal(String::new());

    let UseWebsocketReturn {
        ready_state,
        message,
        send,
        open,
        close,
        ..
    } = use_websocket("ws://127.0.0.1:3027/");


    spawn_local(async move {
        let id = invoke("get_client_id",JsValue::null()).await.as_string().unwrap();
        if !id.is_empty(){
            set_client_id.set(id);
        }
    });



    let send_message = move |_:MouseEvent| {
        send(client_id.get().as_str());
        spawn_local(async move {
            let _ = invoke("start_periodic_screenshots",JsValue::null()).await;
           
        });
    };
    
    let status = move || ready_state.get().to_string();
    
    let connected = move || ready_state.get() == ConnectionReadyState::Open;
    
    let open_connection = move |_:MouseEvent| {
        open();
    };
    
    let close_connection = move |_:MouseEvent| {
        close();
        spawn_local(async move {
            let _ = invoke("stop_periodic_screenshots",JsValue::null()).await;
           
        });
    };


    view! {

        <section class="bg-white dark:bg-gray-900">
            <div class="py-8 px-4 mx-auto max-w-screen-xl text-center lg:py-16">
                <h1 class="mb-4 text-4xl font-extrabold tracking-tight leading-none text-gray-900 md:text-5xl lg:text-6xl dark:text-white">"iRead: Redefining Healthcare with Autonomous Agents"</h1>
                <p class="mb-8 text-lg font-normal text-gray-500 lg:text-xl sm:px-16 lg:px-48 dark:text-gray-400">"Here at Flowbite we focus on markets where technology, innovation, and capital can unlock long-term value and drive economic growth."</p>
                <div class="flex flex-col space-y-4 sm:flex-row sm:justify-center sm:space-y-0">
                   <button class="inline-flex justify-center items-center py-3 px-5 text-base font-medium text-center text-white rounded-lg bg-blue-700 hover:bg-blue-800 focus:ring-4 focus:ring-blue-300 dark:focus:ring-blue-900" on:click=send_message disabled=move || !connected()>"Send"</button>
                    
                   <button class="py-3 px-5 sm:ms-4 text-sm font-medium text-gray-900 focus:outline-none bg-white rounded-lg border border-gray-200 hover:bg-gray-100 hover:text-blue-700 focus:z-10 focus:ring-4 focus:ring-gray-100 dark:focus:ring-gray-700 dark:bg-gray-800 dark:text-gray-400 dark:border-gray-600 dark:hover:text-white dark:hover:bg-gray-70" on:click=open_connection disabled=connected>"Open"</button>
                    
                   
                   <button class="py-3 px-5 sm:ms-4 text-sm font-medium text-gray-900 focus:outline-none bg-white rounded-lg border border-gray-200 hover:bg-gray-100 hover:text-blue-700 focus:z-10 focus:ring-4 focus:ring-gray-100 dark:focus:ring-gray-700 dark:bg-gray-800 dark:text-gray-400 dark:border-gray-600 dark:hover:text-white dark:hover:bg-gray-70" on:click=close_connection disabled=move || !connected()>"Close"</button>
                    // <A href="/register" class="inline-flex justify-center items-center py-3 px-5 text-base font-medium text-center text-white rounded-lg bg-blue-700 hover:bg-blue-800 focus:ring-4 focus:ring-blue-300 dark:focus:ring-blue-900">
                    //     "Register"
                    //     <svg class="w-3.5 h-3.5 ms-2 rtl:rotate-180" aria-hidden="true" xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 14 10">
                    //         <path stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M1 5h12m0 0L9 1m4 4L9 9"/>
                    //     </svg>
                    // </A>
                    // <A href="/login" class="py-3 px-5 sm:ms-4 text-sm font-medium text-gray-900 focus:outline-none bg-white rounded-lg border border-gray-200 hover:bg-gray-100 hover:text-blue-700 focus:z-10 focus:ring-4 focus:ring-gray-100 dark:focus:ring-gray-700 dark:bg-gray-800 dark:text-gray-400 dark:border-gray-600 dark:hover:text-white dark:hover:bg-gray-70">
                    //     "Login"
                    // </A> 
                    <p>"Client ID: " {client_id}</p>

                    <p class="mb-8 text-lg font-normal text-gray-500 lg:text-xl sm:px-16 lg:px-48 dark:text-gray-400">"status: " {status}</p>

                    
                </div>
                <div class="flex flex-col space-y-4 sm:flex-row sm:justify-center sm:space-y-0">
                    <p class="mb-8 text-lg font-normal text-gray-500 lg:text-xl sm:px-16 lg:px-48 dark:text-gray-400">"Receive message: " {move || format!("{:?}", message.get())}</p>
                </div>
            </div>
        </section>
    }
}
use leptos::*;
use crate::components::{main_menu::*, left_menu::*};

#[component]
pub fn Dashboard() -> impl IntoView {
    view! {
        <div class="min-h-screen bg-white">
            <MainMenu />
            <div class="flex">
                <LeftMenu />
                <div class="flex-1 p-10">
                    <h1 class="text-2xl font-semibold text-gray-900">"Dashboard"</h1>
                    <p class="mt-2 text-gray-600">"Welcome to your dashboard!"</p>
                </div>
            </div>
        </div>
    }
}
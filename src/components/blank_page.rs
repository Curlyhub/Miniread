use leptos::*;

#[component]
pub fn BlankPage() -> impl IntoView {
    view! {
        <div class="min-h-screen bg-white p-10">
            <h1 class="text-2xl font-semibold text-gray-900">"Blank Page"</h1>
            <p class="mt-2 text-gray-600">"This is a blank page for your content."</p>
        </div>
    }
}
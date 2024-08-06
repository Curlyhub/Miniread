use leptos::*;

#[component]
pub fn LeftMenu() -> impl IntoView {
    view! {
        <div class="flex flex-col w-64 bg-white border-r border-gray-200">
            <nav class="mt-5 flex-1 px-2 bg-white space-y-1">
                <a href="#" class="group flex items-center px-2 py-2 text-sm font-medium text-gray-600 rounded-md hover:bg-gray-50 hover:text-gray-900">
                    // Insert dashboard icon here
                    "Dashboard"
                </a>
                <a href="#" class="group flex items-center px-2 py-2 text-sm font-medium text-gray-600 rounded-md hover:bg-gray-50 hover:text-gray-900">
                    // Insert team icon here
                    "Team"
                </a>
                <a href="#" class="group flex items-center px-2 py-2 text-sm font-medium text-gray-600 rounded-md hover:bg-gray-50 hover:text-gray-900">
                    // Insert projects icon here
                    "Projects"
                </a>
            </nav>
        </div>
    }
}
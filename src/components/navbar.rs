
use dioxus::prelude::*;


#[component]
pub fn Navbar() -> Element {
    rsx! {
        div { class: "drawer-side z-40",
            label {
                r#for: "my-drawer",
                aria_label: "Close Drawer",
                class: "drawer-overlay",
            }
            ul { class: "menu min-h-full w-64 bg-base-200 p-4 text-base-content",
                li {
                    a { "Menu Item 1" }
                }
                li {
                    a { "Menu Item 2" }
                }
                li {
                    a { "Menu Item 3" }
                }
            }
        }
    }
}


use dioxus::prelude::*;

/// The Home page component that will be rendered when the current route is `[Route::Home]`
#[component]
pub fn Home() -> Element {
    rsx! {
        div { class: "min-h-screen bg-base-200 p-6",
            div { class: "mx-auto max-w-5xl space-y-6",
                div { class: "hero bg-base-100 rounded-box shadow",
                    div { class: "hero-content text-center",
                        div { class: "max-w-lg",
                            h1 { class: "text-4xl font-bold", "Dioxus + DaisyUI Desktop Starter" }
                            p { class: "py-3",
                                "A minimal starter kit for building desktop interfaces with reusable DaisyUI primitives."
                            }
                            div { class: "flex items-center justify-center gap-3",
                                button { class: "btn btn-primary", "Primary Action" }
                                button { class: "btn btn-outline", "Secondary Action" }
                            }
                        }
                    }
                }

                div { class: "grid grid-cols-1 gap-4 md:grid-cols-3",
                    div { class: "stat bg-base-100 rounded-box shadow",
                        div { class: "stat-title", "Platform" }
                        div { class: "stat-value text-primary", "Desktop" }
                        div { class: "stat-desc", "Dioxus 0.7" }
                    }
                    div { class: "stat bg-base-100 rounded-box shadow",
                        div { class: "stat-title", "UI Kit" }
                        div { class: "stat-value text-secondary", "DaisyUI" }
                        div { class: "stat-desc", "Theme-ready components" }
                    }
                    div { class: "stat bg-base-100 rounded-box shadow",
                        div { class: "stat-title", "Build" }
                        div { class: "stat-value text-accent", "Tailwind" }
                        div { class: "stat-desc", "Run npm run css:watch" }
                    }
                }
            }
        }
    }
}

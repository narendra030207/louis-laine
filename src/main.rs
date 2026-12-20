mod components;
mod engine;
mod state;
mod views;

use dioxus::prelude::*;

use state::DesignState;
use views::atelier::Atelier;
use views::home::Home;
use views::patterns::Patterns;
use views::runway::Runway;

#[derive(Debug, Clone, Routable, PartialEq)]
#[rustfmt::skip]
pub enum Route {
    #[layout(Navbar)]
    #[route("/")]
    Home {},
    #[route("/atelier")]
    Atelier {},
    #[route("/runway")]
    Runway {},
    #[route("/patterns")]
    Patterns {},
}

const FAVICON: Asset = asset!("/assets/favicon.ico");
const MAIN_CSS: Asset = asset!("/assets/main.css");
const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let design = use_signal(DesignState::default);
    use_context_provider(|| design);

    rsx! {
        document::Link { rel: "icon", href: FAVICON }
        document::Link { rel: "stylesheet", href: MAIN_CSS }
        document::Link { rel: "stylesheet", href: TAILWIND_CSS }
        div { class: "app-shell",
            Router::<Route> {}
        }
    }
}

#[component]
fn Navbar() -> Element {
    let current_route = use_route::<Route>();

    let link_cls = |target: &Route| {
        if current_route == *target {
            "ll-nav-link active"
        } else {
            "ll-nav-link"
        }
    };

    rsx! {
        header { class: "ll-nav",
            Link { to: Route::Home {}, class: "ll-brand",
                div { class: "ll-brand-mark", "LL" }
                div { class: "ll-brand-text",
                    span { class: "ll-brand-name", "LUISE LANNE" }
                    span { class: "ll-brand-sub", "Paris • Digital Atelier" }
                }
            }

            nav { class: "ll-nav-links",
                Link { to: Route::Home {}, class: link_cls(&Route::Home {}), "Maison" }
                Link { to: Route::Atelier {}, class: link_cls(&Route::Atelier {}), "Atelier" }
                Link { to: Route::Runway {}, class: link_cls(&Route::Runway {}), "Runway" }
                Link { to: Route::Patterns {}, class: link_cls(&Route::Patterns {}), "Patterns" }
            }

            div { class: "ll-nav-actions",
                div { class: "ll-pill-status",
                    span { class: "ll-dot-live" }
                    "WASM Engine Live"
                }
            }
        }

        Outlet::<Route> {}
    }
}

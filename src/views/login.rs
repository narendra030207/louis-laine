use dioxus::prelude::*;

use crate::components::auth_prompt::{AuthFormBody, AuthUser, AuthUserSignal};
use crate::Route;

/// Dedicated `/login` page featuring the same Google & Email/Password authentication form.
#[component]
pub fn Login() -> Element {
    let mut auth_user = use_context::<AuthUserSignal>();
    let nav = use_navigator();

    rsx! {
        main { class: "login-page",
            div { class: "auth-popup-card login-page-card",
                div { class: "auth-header",
                    div { class: "auth-brand",
                        div { class: "auth-brand-icon", "LL" }
                        div { class: "auth-brand-meta",
                            span { class: "auth-brand-title", "LOUIS LAINE" }
                            span { class: "auth-brand-domain", "Digital Couture Atelier" }
                        }
                    }
                }

                if let Some(user) = auth_user.0() {
                    div { style: "display: flex; flex-direction: column; gap: 14px; text-align: center; padding: 10px 0;",
                        div {
                            class: "ll-user-avatar",
                            style: "width: 52px; height: 52px; font-size: 18px; margin: 0 auto;",
                            "{user.initials()}"
                        }
                        h3 { class: "auth-title", "Welcome, {user.name}" }
                        p { class: "auth-subtitle", style: "margin-bottom: 4px;", "{user.email}" }
                        Link {
                            to: Route::Atelier {},
                            class: "btn-gold",
                            style: "width: 100%;",
                            "Open Atelier Studio →"
                        }
                        button {
                            r#type: "button",
                            class: "btn-pwa-danger",
                            style: "width: 100%;",
                            onclick: move |_| {
                                auth_user.0.set(None);
                                let _ = document::eval(
                                    "try { localStorage.removeItem('louis_user_name'); localStorage.removeItem('louis_user_email'); localStorage.removeItem('louis_user_provider'); } catch(_) {}"
                                );
                            },
                            "Sign Out"
                        }
                    }
                } else {
                    AuthFormBody {
                        on_success: move |user: AuthUser| {
                            auth_user.0.set(Some(user));
                            nav.push(Route::Atelier {});
                        },
                    }
                }
            }
        }
    }
}

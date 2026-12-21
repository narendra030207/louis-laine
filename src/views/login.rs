use dioxus::prelude::*;

use crate::components::auth_prompt::{AuthFormBody, AuthUser, AuthUserSignal};
use crate::Route;

/// Dedicated `/login` page featuring the same Google & Email/Password authentication form.
#[component]
pub fn Login() -> Element {
    let mut auth_user = use_context::<AuthUserSignal>();
    let nav = use_navigator();
    let mut show_signout_confirm = use_signal(|| false);

    rsx! {
        main { class: "login-page",
            div { class: "auth-popup-card login-page-card",
                div { class: "auth-header",
                    div { class: "auth-brand",
                        div { class: "auth-brand-icon",
                            svg {
                                view_box: "0 0 100 100",
                                width: "20",
                                height: "20",
                                fill: "none",
                                path {
                                    d: "M 14.83 12.0 L 22.12 12.0 Q 20.91 12.54 20.91 13.89 L 20.91 60.33 L 68.97 60.33 Q 70.32 60.33 70.86 59.11 L 70.86 66.4 Q 70.32 65.19 68.97 65.19 L 16.05 65.19 L 16.05 13.89 Q 16.05 12.54 14.83 12.0 Z M 34.54 33.46 L 41.83 33.46 Q 40.62 34.0 40.62 35.35 L 40.62 81.93 L 83.28 81.93 Q 84.63 81.93 85.17 80.71 L 85.17 88.0 Q 84.63 86.79 83.28 86.79 L 35.76 86.79 L 35.76 35.35 Q 35.76 34.0 34.54 33.46 Z",
                                    fill: "#f0d399",
                                }
                            }
                        }
                        div { class: "auth-brand-meta",
                            span { class: "auth-brand-title", "LOUIS LAINE" }
                            span { class: "auth-brand-domain", "Digital Couture Atelier" }
                        }
                    }
                }

                if let Some(user) = auth_user.0() {
                    div { style: "display: flex; flex-direction: column; gap: 14px; text-align: center; padding: 10px 0;",
                        if let Some(pic) = user.picture.clone() {
                            img {
                                src: "{pic}",
                                alt: "{user.name}",
                                class: "ll-user-avatar",
                                style: "width: 56px; height: 56px; object-fit: cover; margin: 0 auto;",
                            }
                        } else {
                            div {
                                class: "ll-user-avatar",
                                style: "width: 52px; height: 52px; font-size: 18px; margin: 0 auto;",
                                "{user.initials()}"
                            }
                        }
                        h3 { class: "auth-title", "Welcome, {user.name}" }
                        p { class: "auth-subtitle", style: "margin-bottom: 4px;", "{user.email}" }
                        Link {
                            to: Route::Shop {},
                            class: "btn-gold",
                            style: "width: 100%;",
                            "Start Shopping"
                        }
                        button {
                            r#type: "button",
                            class: "btn-pwa-danger",
                            style: "width: 100%;",
                            onclick: move |_| show_signout_confirm.set(true),
                            "Sign Out"
                        }
                    }
                } else {
                    AuthFormBody {
                        on_success: move |user: AuthUser| {
                            auth_user.0.set(Some(user));
                            nav.push(Route::Shop {});
                        },
                    }
                }
            }

            if show_signout_confirm() {
                div {
                    class: "pwa-modal-backdrop",
                    onclick: move |_| show_signout_confirm.set(false),
                    div {
                        class: "pwa-modal-card",
                        style: "max-width: 380px; text-align: center;",
                        onclick: move |e| e.stop_propagation(),
                        div { class: "pwa-modal-head", style: "justify-content: center;",
                            h3 { class: "pwa-modal-title", "Sign Out?" }
                        }
                        p { class: "pwa-modal-desc",
                            "Are you sure you want to sign out of your LOUIS LAINE account?"
                        }
                        div { class: "pwa-modal-actions", style: "justify-content: center; gap: 12px;",
                            button {
                                r#type: "button",
                                class: "btn-ghost",
                                style: "flex: 1; padding: 10px 18px;",
                                onclick: move |_| show_signout_confirm.set(false),
                                "No, Stay"
                            }
                            button {
                                r#type: "button",
                                class: "btn-pwa-danger",
                                style: "flex: 1; padding: 10px 18px;",
                                onclick: move |_| {
                                    show_signout_confirm.set(false);
                                    auth_user.0.set(None);
                                    let _ = document::eval(
                                        "if (typeof window.__louisClearSession === 'function') { window.__louisClearSession(); }"
                                    );
                                },
                                "Yes, Sign Out"
                            }
                        }
                    }
                }
            }
        }
    }
}

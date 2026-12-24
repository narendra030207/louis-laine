use dioxus::prelude::*;

use crate::components::auth_prompt::{clear_user_session, AuthModalSignal, AuthUserSignal};
use crate::components::state::StoreState;
use crate::Route;

/// Modern Material 3 Account & Profile hub (`/account`) matching LOUIS LAINE's MD3 surface language.
#[component]
pub fn Account() -> Element {
    let mut store = use_context::<Signal<StoreState>>();
    let mut auth_modal = use_context::<AuthModalSignal>();
    let auth_user = use_context::<AuthUserSignal>();
    let mut avatar_failed = use_signal(|| false);
    let mut confirm_signout = use_signal(|| false);

    let user_opt = auth_user.0();
    let active_picture = user_opt.as_ref().and_then(|u| u.picture.clone());
    use_effect(move || {
        let _ = &active_picture;
        avatar_failed.set(false);
    });
    let st = store();
    let bag_count = st.cart_count();
    let wish_count = st.wishlist.len();
    let currency_sym = st.currency_symbol();
    let currency_code = if st.is_inr() { "INR" } else { "USD" };
    let currency_sub = if st.is_inr() {
        "Rupees • ₹ (INR)"
    } else {
        "Dollar • $ (USD)"
    };

    rsx! {
        main { class: "profile-page",
            // Material 3 Elevated Hero Card
            section { class: "profile-hero-card",
                if let Some(user) = user_opt.clone() {
                    div { class: "profile-identity",
                        if let Some(pic) = user.picture.clone().filter(|p| !p.trim().is_empty() && !avatar_failed()) {
                            img {
                                src: "{pic}",
                                alt: "{user.name}",
                                referrerpolicy: "no-referrer",
                                class: "profile-avatar profile-avatar-img",
                                onerror: move |_| avatar_failed.set(true),
                            }
                        } else {
                            div { class: "profile-avatar", "{user.initials()}" }
                        }
                        div { class: "profile-meta",
                            span { class: "profile-provider-badge",
                                if user.provider == "google" { "Google Account" } else { "Atelier Member" }
                            }
                            h1 { class: "profile-name", "{user.name}" }
                            p { class: "profile-email", "{user.email}" }
                        }
                    }
                    button {
                        r#type: "button",
                        class: "md3-tonal-btn profile-signout-btn",
                        onclick: move |_| confirm_signout.set(true),
                        "Sign Out"
                    }
                } else {
                    div { class: "profile-identity",
                        div { class: "profile-avatar",
                            svg {
                                width: "28",
                                height: "28",
                                view_box: "0 0 24 24",
                                fill: "none",
                                stroke: "currentColor",
                                stroke_width: "1.8",
                                stroke_linecap: "round",
                                stroke_linejoin: "round",
                                path { d: "M20 21v-2a4 4 0 0 0-4-4H8a4 4 0 0 0-4 4v2" }
                                circle { cx: "12", cy: "7", r: "4" }
                            }
                        }
                        div { class: "profile-meta",
                            h1 { class: "profile-name", "Welcome to LOUIS LAINE" }
                            p { class: "profile-subtitle", "Sign in to sync your saved wishlist, orders, and preferences." }
                        }
                    }
                    button {
                        r#type: "button",
                        class: "btn-gold profile-signin-btn",
                        style: "border-radius: 999px;",
                        onclick: move |_| auth_modal.0.set(true),
                        "Sign In / Create Account"
                    }
                }
            }

            // Material 3 Quick Stats Row
            section { class: "profile-stats-grid",
                Link { to: Route::Wishlist {}, class: "profile-stat-card",
                    span { class: "profile-stat-val", "{wish_count}" }
                    span { class: "profile-stat-lbl", "Saved Wishlist" }
                }
                button {
                    r#type: "button",
                    class: "profile-stat-card",
                    onclick: move |_| store.with_mut(|s| s.cart_open = true),
                    span { class: "profile-stat-val", "{bag_count}" }
                    span { class: "profile-stat-lbl", "Shopping Bag" }
                }
                button {
                    r#type: "button",
                    class: "profile-stat-card",
                    onclick: move |_| store.with_mut(|s| s.region_modal_open = true),
                    span { class: "profile-stat-val", "{currency_sym}" }
                    span { class: "profile-stat-lbl", "{currency_code} • Change" }
                }
            }

            // Material 3 Navigation Surface with Tonal Icon Badges
            section { class: "profile-menu-card",
                h2 { class: "profile-menu-heading", "Account & Support" }

                Link { to: Route::CategoryPage {}, class: "profile-menu-row",
                    div { class: "profile-menu-left",
                        div { class: "md3-contact-icon-badge profile-menu-badge",
                            svg {
                                width: "20",
                                height: "20",
                                view_box: "0 0 24 24",
                                fill: "none",
                                stroke: "currentColor",
                                stroke_width: "1.9",
                                rect { x: "3", y: "3", width: "7", height: "7", rx: "1.5" }
                                rect { x: "14", y: "3", width: "7", height: "7", rx: "1.5" }
                                rect { x: "3", y: "14", width: "7", height: "7", rx: "1.5" }
                                rect { x: "14", y: "14", width: "7", height: "7", rx: "1.5" }
                            }
                        }
                        div { class: "profile-menu-text",
                            span { class: "profile-menu-title", "Browse Categories" }
                            span { class: "profile-menu-sub", "T-shirts, shirts, jeans, trousers & outerwear" }
                        }
                    }
                    span { class: "profile-chevron", "›" }
                }

                Link { to: Route::Wishlist {}, class: "profile-menu-row",
                    div { class: "profile-menu-left",
                        div { class: "md3-contact-icon-badge profile-menu-badge",
                            svg {
                                width: "20",
                                height: "20",
                                view_box: "0 0 24 24",
                                fill: "none",
                                stroke: "currentColor",
                                stroke_width: "1.9",
                                path { d: "M20.84 4.61a5.5 5.5 0 0 0-7.78 0L12 5.67l-1.06-1.06a5.5 5.5 0 0 0-7.78 7.78l1.06 1.06L12 21.23l7.78-7.78 1.06-1.06a5.5 5.5 0 0 0 0-7.78z" }
                            }
                        }
                        div { class: "profile-menu-text",
                            span { class: "profile-menu-title", "Saved Wishlist" }
                            span { class: "profile-menu-sub", "{wish_count} saved pieces" }
                        }
                    }
                    span { class: "profile-chevron", "›" }
                }

                Link { to: Route::Contact {}, class: "profile-menu-row",
                    div { class: "profile-menu-left",
                        div { class: "md3-contact-icon-badge profile-menu-badge",
                            svg {
                                width: "20",
                                height: "20",
                                view_box: "0 0 24 24",
                                fill: "none",
                                stroke: "currentColor",
                                stroke_width: "1.9",
                                path { d: "M21 15a2 2 0 0 1-2 2H7l-4 4V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2z" }
                            }
                        }
                        div { class: "profile-menu-text",
                            span { class: "profile-menu-title", "Contact Concierge" }
                            span { class: "profile-menu-sub", "Client support • 10 AM – 6 PM" }
                        }
                    }
                    span { class: "profile-chevron", "›" }
                }

                button {
                    r#type: "button",
                    class: "profile-menu-row",
                    onclick: move |_| store.with_mut(|s| s.region_modal_open = true),
                    div { class: "profile-menu-left",
                        div { class: "md3-contact-icon-badge profile-menu-badge",
                            svg {
                                width: "20",
                                height: "20",
                                view_box: "0 0 24 24",
                                fill: "none",
                                stroke: "currentColor",
                                stroke_width: "1.9",
                                circle { cx: "12", cy: "12", r: "10" }
                                line { x1: "2", y1: "12", x2: "22", y2: "12" }
                                path { d: "M12 2a15.3 15.3 0 0 1 4 10 15.3 15.3 0 0 1-4 10 15.3 15.3 0 0 1-4-10 15.3 15.3 0 0 1 4-10z" }
                            }
                        }
                        div { class: "profile-menu-text",
                            span { class: "profile-menu-title", "Currency" }
                            span { class: "profile-menu-sub", "{currency_sub}" }
                        }
                    }
                    span { class: "profile-chevron", "›" }
                }

                Link { to: Route::PrivacyPolicy {}, class: "profile-menu-row",
                    div { class: "profile-menu-left",
                        div { class: "md3-contact-icon-badge profile-menu-badge",
                            svg {
                                width: "20",
                                height: "20",
                                view_box: "0 0 24 24",
                                fill: "none",
                                stroke: "currentColor",
                                stroke_width: "1.9",
                                path { d: "M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z" }
                            }
                        }
                        div { class: "profile-menu-text",
                            span { class: "profile-menu-title", "Privacy Policy" }
                            span { class: "profile-menu-sub", "Account data & security" }
                        }
                    }
                    span { class: "profile-chevron", "›" }
                }

                Link { to: Route::Terms {}, class: "profile-menu-row",
                    div { class: "profile-menu-left",
                        div { class: "md3-contact-icon-badge profile-menu-badge",
                            svg {
                                width: "20",
                                height: "20",
                                view_box: "0 0 24 24",
                                fill: "none",
                                stroke: "currentColor",
                                stroke_width: "1.9",
                                path { d: "M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z" }
                                polyline { points: "14 2 14 8 20 8" }
                            }
                        }
                        div { class: "profile-menu-text",
                            span { class: "profile-menu-title", "Terms & Conditions" }
                            span { class: "profile-menu-sub", "Orders, delivery & returns" }
                        }
                    }
                    span { class: "profile-chevron", "›" }
                }
            }

            if confirm_signout() {
                div {
                    class: "md3-dialog-scrim",
                    onclick: move |_| confirm_signout.set(false),
                    div {
                        class: "md3-dialog-surface",
                        role: "dialog",
                        aria_modal: "true",
                        aria_labelledby: "md3-signout-title",
                        onclick: move |e| e.stop_propagation(),

                        div { class: "md3-dialog-header",
                            h3 { id: "md3-signout-title", class: "md3-dialog-title", "Sign Out" }
                        }
                        p { class: "md3-dialog-body",
                            "Are you sure you want to sign out of your LOUIS LAINE account?"
                        }
                        div { class: "md3-dialog-actions",
                            button {
                                r#type: "button",
                                class: "md3-text-btn",
                                onclick: move |_| confirm_signout.set(false),
                                "No"
                            }
                            button {
                                r#type: "button",
                                class: "btn-gold",
                                style: "padding: 10px 20px; border-radius: 999px;",
                                onclick: move |_| {
                                    clear_user_session(auth_user.0);
                                    confirm_signout.set(false);
                                },
                                "Yes"
                            }
                        }
                    }
                }
            }
        }
    }
}

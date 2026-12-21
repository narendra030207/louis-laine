use dioxus::prelude::*;

use crate::state::{find_country, StoreState, COUNTRIES};

/// Luxury Country & State selector modal that updates currency across the entire store & checkout.
#[component]
pub fn RegionModal() -> Element {
    let mut store = use_context::<Signal<StoreState>>();
    let s = store();

    if !s.region_modal_open {
        return rsx! {};
    }

    let active_country = s.country();

    let close_modal = move |_| {
        store.with_mut(|st| st.region_modal_open = false);
    };

    let persist_region = |code: &str, state: &str| {
        let code_esc = code.replace('\'', "");
        let state_esc = state.replace('\'', "");
        let js = format!(
            "try {{ localStorage.setItem('louis_country', '{code_esc}'); localStorage.setItem('louis_state', '{state_esc}'); }} catch(_) {{}}"
        );
        let _ = document::eval(&js);
    };

    rsx! {
        div { class: "pwa-modal-backdrop", onclick: close_modal,
            div {
                class: "pwa-modal-card",
                style: "max-width: 440px;",
                onclick: move |e| e.stop_propagation(),

                div { class: "pwa-modal-head",
                    h3 { class: "pwa-modal-title", "Country & Currency" }
                    button {
                        r#type: "button",
                        class: "pwa-modal-close",
                        onclick: close_modal,
                        svg {
                            width: "16",
                            height: "16",
                            fill: "none",
                            stroke: "currentColor",
                            stroke_width: "2.5",
                            stroke_linecap: "round",
                            stroke_linejoin: "round",
                            view_box: "0 0 24 24",
                            path { d: "M18 6L6 18M6 6l12 12" }
                        }
                    }
                }

                p { class: "pwa-modal-desc",
                    "Select your delivery country and state to display prices and payments in your local currency."
                }

                div { class: "auth-field",
                    label { class: "auth-label", "Country / Currency" }
                    select {
                        class: "auth-input",
                        value: "{s.country_code}",
                        onchange: move |e| {
                            let new_code = e.value();
                            let c = find_country(&new_code);
                            let default_state = c.states.first().copied().unwrap_or("");
                            persist_region(c.code, default_state);
                            store.with_mut(|st| {
                                st.country_code = c.code.to_string();
                                st.state_name = default_state.to_string();
                                st.toast = Some(format!(
                                    "Currency updated to {} ({})",
                                    c.name, c.currency_code
                                ));
                            });
                        },
                        for c in COUNTRIES {
                            option {
                                value: "{c.code}",
                                selected: c.code == s.country_code,
                                "{c.name} — {c.currency_symbol.trim()} {c.currency_code}"
                            }
                        }
                    }
                }

                div { class: "auth-field",
                    label { class: "auth-label", "State / Region" }
                    select {
                        class: "auth-input",
                        value: "{s.state_name}",
                        onchange: move |e| {
                            let new_state = e.value();
                            let code = store().country_code.clone();
                            persist_region(&code, &new_state);
                            store.with_mut(|st| st.state_name = new_state);
                        },
                        for st_opt in active_country.states {
                            option {
                                value: "{st_opt}",
                                selected: *st_opt == s.state_name,
                                "{st_opt}"
                            }
                        }
                    }
                }

                div { class: "pwa-modal-actions",
                    button {
                        r#type: "button",
                        class: "btn-gold",
                        style: "width: 100%; padding: 11px 20px;",
                        onclick: close_modal,
                        "Apply {active_country.currency_symbol.trim()} {active_country.currency_code}"
                    }
                }
            }
        }
    }
}

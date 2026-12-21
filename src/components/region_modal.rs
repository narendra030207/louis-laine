use dioxus::prelude::*;

use crate::components::state::{find_country, StoreState, COUNTRIES};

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
                    "Select your delivery country and state. Prices are based in INR (₹) and converted live to your local currency."
                }

                if active_country.currency_code != "INR" {
                    {
                        let r = s.rates.rate_for(active_country.currency_code);
                        let inv = if r > 0.0 { 1.0 / r } else { 0.0 };
                        let status_lbl = if s.rates.is_live { "Live rate" } else { "Est. rate" };
                        rsx! {
                            div { class: "auth-info", style: "margin-bottom: 4px; font-family: var(--font-mono); font-size: 11px;",
                                "{status_lbl}: 1 {active_country.currency_code} ≈ ₹{inv:.2}"
                            }
                        }
                    }
                }

                div { class: "md3-field",
                    span { class: "md3-field-label", "Country / Currency" }
                    select {
                        class: "md3-select",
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
                    span { class: "md3-select-chevron", "▾" }
                }

                div { class: "md3-field",
                    span { class: "md3-field-label", "State / Region" }
                    select {
                        class: "md3-select",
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
                    span { class: "md3-select-chevron", "▾" }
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

use dioxus::prelude::*;

use crate::components::state::{find_country, StoreState, COUNTRIES};

/// Native Material 3 Country selector dialog with custom Material 3 Exposed Dropdown Menu
/// and live USD-based global currency rate comparison.
/// Delivery state selection is kept exclusively on the Checkout page.
#[component]
pub fn RegionModal() -> Element {
    let mut store = use_context::<Signal<StoreState>>();
    let mut menu_open = use_signal(|| false);
    let s = store();

    if !s.region_modal_open {
        return rsx! {};
    }

    let active_country = s.country();
    let status_lbl = if s.rates.is_live {
        "Live FX"
    } else {
        "Est. FX"
    };

    let close_modal = move |_| {
        menu_open.set(false);
        store.with_mut(|st| st.region_modal_open = false);
    };

    let persist_country = |code: &str, state: &str| {
        let code_esc = code.replace('\'', "");
        let state_esc = state.replace('\'', "");
        let js = format!(
            "try {{ localStorage.setItem('louis_country', '{code_esc}'); localStorage.setItem('louis_state', '{state_esc}'); }} catch(_) {{}}"
        );
        let _ = document::eval(&js);
    };

    rsx! {
        div { class: "md3-dialog-scrim", onclick: close_modal,
            div {
                class: "md3-dialog-surface",
                role: "dialog",
                aria_modal: "true",
                aria_labelledby: "md3-country-dialog-title",
                onclick: move |e| {
                    e.stop_propagation();
                    menu_open.set(false);
                },

                div { class: "md3-dialog-header",
                    h3 { id: "md3-country-dialog-title", class: "md3-dialog-title", "Select Country" }
                    button {
                        r#type: "button",
                        class: "md3-icon-btn",
                        aria_label: "Close",
                        onclick: close_modal,
                        svg {
                            width: "20",
                            height: "20",
                            fill: "none",
                            stroke: "currentColor",
                            stroke_width: "2",
                            stroke_linecap: "round",
                            stroke_linejoin: "round",
                            view_box: "0 0 24 24",
                            path { d: "M18 6L6 18M6 6l12 12" }
                        }
                    }
                }

                p { class: "md3-dialog-body",
                    "Choose your country. All currency comparisons are anchored to the US Dollar (USD) as the universal global benchmark."
                }

                div {
                    class: "md3-select-field",
                    onclick: move |e| e.stop_propagation(),

                    span {
                        class: if menu_open() { "md3-outlined-label focused" } else { "md3-outlined-label" },
                        "Country"
                    }

                    button {
                        r#type: "button",
                        class: if menu_open() { "md3-outlined-select md3-menu-trigger open" } else { "md3-outlined-select md3-menu-trigger" },
                        aria_haspopup: "listbox",
                        aria_expanded: if menu_open() { "true" } else { "false" },
                        onclick: move |_| menu_open.set(!menu_open()),
                        span { class: "md3-menu-trigger-text", "{active_country.name}" }
                        svg {
                            class: if menu_open() { "md3-select-arrow open" } else { "md3-select-arrow" },
                            width: "20",
                            height: "20",
                            view_box: "0 0 24 24",
                            fill: "currentColor",
                            path { d: "M7 10l5 5 5-5z" }
                        }
                    }

                    if menu_open() {
                        div {
                            class: "md3-menu-surface",
                            role: "listbox",
                            aria_label: "Country",
                            for c in COUNTRIES {
                                {
                                    let is_selected = c.code == s.country_code;
                                    let c_code = c.code;
                                    rsx! {
                                        button {
                                            r#type: "button",
                                            role: "option",
                                            aria_selected: if is_selected { "true" } else { "false" },
                                            class: if is_selected { "md3-menu-item selected" } else { "md3-menu-item" },
                                            onclick: move |_| {
                                                let picked = find_country(c_code);
                                                let default_state = picked.states.first().copied().unwrap_or("");
                                                persist_country(picked.code, default_state);
                                                store.with_mut(|st| {
                                                    st.country_code = picked.code.to_string();
                                                    st.state_name = default_state.to_string();
                                                    st.toast = Some(format!("Country updated to {}", picked.name));
                                                });
                                                menu_open.set(false);
                                            },
                                            span { "{c.name}" }
                                            if is_selected {
                                                svg {
                                                    width: "18",
                                                    height: "18",
                                                    view_box: "0 0 24 24",
                                                    fill: "none",
                                                    stroke: "currentColor",
                                                    stroke_width: "2.4",
                                                    stroke_linecap: "round",
                                                    stroke_linejoin: "round",
                                                    path { d: "M20 6L9 17l-5-5" }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                div { class: "md3-fx-card",
                    div { class: "md3-fx-head",
                        span { "Global Rates vs. 1 USD" }
                        span { class: "md3-fx-pill", "{status_lbl}" }
                    }
                    div { class: "md3-fx-grid",
                        for (code, sym) in [
                            ("INR", "₹"),
                            ("EUR", "€"),
                            ("GBP", "£"),
                            ("CAD", "CA$"),
                            ("AUD", "A$"),
                            ("AED", "AED "),
                            ("JPY", "¥"),
                        ] {
                            {
                                let rate = s.rates.per_usd(code);
                                let is_active = active_country.currency_code == code;
                                let formatted = if code == "JPY" {
                                    format!("{sym}{rate:.0}")
                                } else {
                                    format!("{sym}{rate:.2}")
                                };
                                rsx! {
                                    div {
                                        class: if is_active { "md3-fx-row active" } else { "md3-fx-row" },
                                        span { class: "md3-fx-code", "1 USD → {code}" }
                                        strong { class: "md3-fx-val", "{formatted}" }
                                    }
                                }
                            }
                        }
                    }
                }

                div { class: "md3-dialog-actions",
                    button {
                        r#type: "button",
                        class: "md3-text-btn",
                        onclick: close_modal,
                        "Cancel"
                    }
                    button {
                        r#type: "button",
                        class: "md3-filled-btn",
                        onclick: close_modal,
                        "Done"
                    }
                }
            }
        }
    }
}

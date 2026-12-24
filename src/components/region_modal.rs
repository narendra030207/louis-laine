use dioxus::prelude::*;

use crate::components::state::StoreState;

const CURRENCY_OPTIONS: [(&str, &str); 2] = [("INR", "Rupees (₹ INR)"), ("USD", "Dollar ($ USD)")];

/// Native Material 3 Currency selector dialog with two currency options: Rupees (₹ INR) or Dollar ($ USD).
#[component]
pub fn RegionModal() -> Element {
    let mut store = use_context::<Signal<StoreState>>();
    let mut menu_open = use_signal(|| false);
    let s = store();

    if !s.region_modal_open {
        return rsx! {};
    }

    let status_lbl = if s.rates.is_live {
        "Live FX"
    } else {
        "Est. FX"
    };
    let inr_per_usd = s.rates.per_usd("INR");

    let close_modal = move |_| {
        menu_open.set(false);
        store.with_mut(|st| st.region_modal_open = false);
    };

    let persist_currency = |code: &str| {
        let esc = code.replace('\'', "");
        let js =
            format!("try {{ localStorage.setItem('louis_currency', '{esc}'); }} catch(_) {{}}");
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
                    h3 { id: "md3-country-dialog-title", class: "md3-dialog-title", "Select Currency" }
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
                    "Prices automatically show Rupees (₹) in India and Dollar ($) worldwide, or switch manually below."
                }

                div {
                    class: "md3-select-field",
                    onclick: move |e| e.stop_propagation(),

                    span {
                        class: if menu_open() { "md3-outlined-label focused" } else { "md3-outlined-label" },
                        "Currency"
                    }

                    button {
                        r#type: "button",
                        class: if menu_open() { "md3-outlined-select md3-menu-trigger open" } else { "md3-outlined-select md3-menu-trigger" },
                        aria_haspopup: "listbox",
                        aria_expanded: if menu_open() { "true" } else { "false" },
                        onclick: move |_| menu_open.set(!menu_open()),
                        span { class: "md3-menu-trigger-text", "{s.currency_label()}" }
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
                            aria_label: "Currency",
                            for (code, label) in CURRENCY_OPTIONS {
                                {
                                    let is_selected = (code == "INR" && s.is_inr()) || (code == "USD" && !s.is_inr());
                                    rsx! {
                                        button {
                                            r#type: "button",
                                            role: "option",
                                            aria_selected: if is_selected { "true" } else { "false" },
                                            class: if is_selected { "md3-menu-item selected" } else { "md3-menu-item" },
                                            onclick: move |_| {
                                                persist_currency(code);
                                                store.with_mut(|st| {
                                                    st.currency_code = code.to_string();
                                                    st.toast = Some(format!("Currency set to {label}"));
                                                });
                                                menu_open.set(false);
                                            },
                                            span { "{label}" }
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
                        span { "Exchange Reference" }
                        span { class: "md3-fx-pill", "{status_lbl}" }
                    }
                    div { class: "md3-fx-grid", style: "grid-template-columns: 1fr;",
                        div { class: "md3-fx-row active",
                            span { class: "md3-fx-code", "1 USD → INR" }
                            strong { class: "md3-fx-val", "₹{inr_per_usd:.2}" }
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

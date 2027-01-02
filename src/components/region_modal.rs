use dioxus::prelude::*;

use crate::components::state::{escape_js_str, StoreState};

const CURRENCY_OPTIONS: [(&str, &str); 2] = [("INR", "INR (₹)"), ("USD", "US Dollar ($)")];

/// WhatsApp-style top-right anchored overflow menu with strictly two options: INR (₹) and US Dollar ($).
#[component]
pub fn RegionModal() -> Element {
    let mut store = use_context::<Signal<StoreState>>();
    let s = store();

    if !s.region_modal_open {
        return rsx! {};
    }

    let close_menu = move |_| {
        store.with_mut(|st| st.region_modal_open = false);
    };

    let persist_currency = |code: &str| {
        let esc = escape_js_str(code);
        let js =
            format!("try {{ localStorage.setItem('louis_currency', '{esc}'); }} catch(_) {{}}");
        let _ = document::eval(&js);
    };

    rsx! {
        div { class: "wa-currency-backdrop", onclick: close_menu,
            div {
                class: "wa-currency-menu",
                role: "menu",
                aria_label: "Select currency",
                onclick: move |e| e.stop_propagation(),

                for (code, label) in CURRENCY_OPTIONS {
                    {
                        let is_selected = (code == "INR" && s.is_inr()) || (code == "USD" && !s.is_inr());
                        rsx! {
                            button {
                                r#type: "button",
                                role: "menuitemradio",
                                aria_checked: if is_selected { "true" } else { "false" },
                                class: if is_selected { "wa-currency-item active" } else { "wa-currency-item" },
                                onclick: move |_| {
                                    persist_currency(code);
                                    store.with_mut(|st| {
                                        st.currency_code = code.to_string();
                                        st.region_modal_open = false;
                                        st.toast = Some(format!("Currency switched to {label}"));
                                    });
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
}

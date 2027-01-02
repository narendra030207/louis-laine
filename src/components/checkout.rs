use dioxus::prelude::*;

use crate::components::state::{
    escape_js_str, find_country, find_product, is_valid_email, order_code_for_subtotal, StoreState,
    COUNTRIES,
};
use crate::Route;

#[component]
pub fn Checkout() -> Element {
    let mut store = use_context::<Signal<StoreState>>();
    let mut full_name = use_signal(String::new);
    let mut email = use_signal(String::new);
    let mut address = use_signal(String::new);
    let mut city = use_signal(String::new);
    let mut postal = use_signal(String::new);
    let mut express_shipping = use_signal(|| false);
    let mut payment_method = use_signal(|| "card".to_string());
    let mut error_msg = use_signal(|| None::<String>);
    let mut placed_order_id = use_signal(|| None::<String>);

    let s = store();
    let active_country = s.country();
    let subtotal = s.subtotal();
    let shipping_label = "Free";
    let std_ship_label = "Free";
    let exp_ship_label = "Free";
    let subtotal_str = s.format_price(subtotal);
    let total = s.total(express_shipping());
    let total_str = s.format_price(total);
    let currency_code = s.active_currency_code();

    if let Some(order_id) = placed_order_id() {
        return rsx! {
            main { class: "login-page",
                div { class: "auth-popup-card login-page-card", style: "max-width: 480px; text-align: center; padding: 36px 28px;",
                    div { class: "order-check-circle", "✓" }
                    h1 { class: "legal-title", style: "font-size: 32px; margin-bottom: 8px;", "Order Confirmed" }
                    p { class: "auth-subtitle", style: "margin-bottom: 18px;",
                        "Thank you for shopping with LOUIS LAINE. Your readymade order is being prepared for dispatch."
                    }
                    div { class: "order-id-pill", "Order ID: {order_id}" }
                    div { style: "display: flex; flex-direction: column; gap: 10px; margin-top: 22px;",
                        Link { to: Route::CategoryPage {}, class: "btn-gold", style: "width: 100%;", "Continue Shopping" }
                        Link { to: Route::Home {}, class: "btn-ghost", style: "width: 100%;", "Back to Home" }
                    }
                }
            }
        };
    }

    if s.cart.is_empty() {
        return rsx! {
            main { class: "login-page",
                div { class: "auth-popup-card login-page-card", style: "text-align: center; padding: 36px 28px;",
                    h2 { class: "auth-title", "Your bag is empty" }
                    p { class: "auth-subtitle", "Add items to your shopping bag before checking out." }
                    Link { to: Route::CategoryPage {}, class: "btn-gold", style: "width: 100%;", "Browse Collection" }
                }
            }
        };
    }

    let submit_order = move |e: FormEvent| {
        e.prevent_default();
        if full_name().trim().is_empty()
            || !is_valid_email(&email())
            || address().trim().is_empty()
            || city().trim().is_empty()
            || postal().trim().is_empty()
        {
            error_msg.set(Some(
                "Please fill in all shipping fields with a valid email address.".to_string(),
            ));
            return;
        }
        error_msg.set(None);
        let order_code = order_code_for_subtotal(subtotal);
        store.with_mut(|st| {
            st.cart.clear();
            st.last_order_id = Some(order_code.clone());
            st.toast = Some(format!("Order {order_code} placed!"));
        });
        placed_order_id.set(Some(order_code));
    };

    rsx! {
        main { class: "checkout-page",
            header { class: "shop-header", style: "margin-bottom: 24px;",
                div {
                    div { class: "section-eyebrow", "Secure Checkout" }
                    h1 { class: "section-title", "Complete Your Order" }
                }
                Link { to: Route::CategoryPage {}, class: "btn-ghost", "Continue Shopping" }
            }

            form { class: "checkout-grid", onsubmit: submit_order,
                div { class: "legal-card", style: "margin-bottom: 0;",
                    h2 { class: "checkout-sec-title", "1. Shipping Address" }

                    if let Some(err) = error_msg() {
                        div { class: "auth-error", "{err}" }
                    }

                    div { class: "checkout-row-2",
                        div { class: "auth-field",
                            label { class: "auth-label", "Full Name" }
                            input {
                                class: "auth-input",
                                r#type: "text",
                                placeholder: "Aarav Sharma",
                                value: "{full_name}",
                                oninput: move |e| full_name.set(e.value()),
                            }
                        }
                        div { class: "auth-field",
                            label { class: "auth-label", "Email Address" }
                            input {
                                class: "auth-input",
                                r#type: "email",
                                placeholder: "you@example.com",
                                value: "{email}",
                                oninput: move |e| email.set(e.value()),
                            }
                        }
                    }

                    div { class: "checkout-row-2",
                        div { class: "md3-field",
                            span { class: "md3-field-label", "Country" }
                            select {
                                class: "md3-select",
                                value: "{s.country_code}",
                                onchange: move |e| {
                                    let code = e.value();
                                    let c = find_country(&code);
                                    let default_state = c.states.first().copied().unwrap_or("");
                                    let js = format!(
                                        "try {{ localStorage.setItem('louis_country', '{}'); localStorage.setItem('louis_state', '{}'); }} catch(_) {{}}",
                                        escape_js_str(c.code),
                                        escape_js_str(default_state)
                                    );
                                    let _ = document::eval(&js);
                                    store.with_mut(|st| {
                                        st.country_code = c.code.to_string();
                                        st.state_name = default_state.to_string();
                                    });
                                },
                                for c in COUNTRIES {
                                    option {
                                        value: "{c.code}",
                                        selected: c.code == s.country_code,
                                        "{c.name} ({c.code})"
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
                                    let st_val = e.value();
                                    let code = store().country_code.clone();
                                    let js = format!(
                                        "try {{ localStorage.setItem('louis_country', '{}'); localStorage.setItem('louis_state', '{}'); }} catch(_) {{}}",
                                        escape_js_str(&code),
                                        escape_js_str(&st_val)
                                    );
                                    let _ = document::eval(&js);
                                    store.with_mut(|st| st.state_name = st_val);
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
                    }

                    div { class: "auth-field",
                        label { class: "auth-label", "Street Address" }
                        input {
                            class: "auth-input",
                            r#type: "text",
                            placeholder: "42 Avenue Montaigne, Apt 4B",
                            value: "{address}",
                            oninput: move |e| address.set(e.value()),
                        }
                    }

                    div { class: "checkout-row-2",
                        div { class: "auth-field",
                            label { class: "auth-label", "City" }
                            input {
                                class: "auth-input",
                                r#type: "text",
                                placeholder: "Mumbai / Paris / New York",
                                value: "{city}",
                                oninput: move |e| city.set(e.value()),
                            }
                        }
                        div { class: "auth-field",
                            label { class: "auth-label", "Postal Code" }
                            input {
                                class: "auth-input",
                                r#type: "text",
                                placeholder: "400001",
                                value: "{postal}",
                                oninput: move |e| postal.set(e.value()),
                            }
                        }
                    }

                    h2 { class: "checkout-sec-title", style: "margin-top: 24px;", "2. Delivery Speed" }
                    div { class: "checkout-options",
                        button {
                            r#type: "button",
                            class: if !express_shipping() { "checkout-opt active" } else { "checkout-opt" },
                            onclick: move |_| express_shipping.set(false),
                            span { "Standard (3–5 days)" }
                            strong { "{std_ship_label}" }
                        }
                        button {
                            r#type: "button",
                            class: if express_shipping() { "checkout-opt active" } else { "checkout-opt" },
                            onclick: move |_| express_shipping.set(true),
                            span { "Express Air (1–2 days)" }
                            strong { "{exp_ship_label}" }
                        }
                    }

                    h2 { class: "checkout-sec-title", style: "margin-top: 24px;", "3. Payment Method" }
                    div { class: "checkout-options three",
                        for (key, lbl) in [
                            ("card", "Card"),
                            ("upi", "UPI / Wallet"),
                            ("cod", "Cash on Delivery"),
                        ] {
                            button {
                                r#type: "button",
                                class: if payment_method() == key { "checkout-opt active" } else { "checkout-opt" },
                                onclick: move |_| payment_method.set(key.to_string()),
                                span { "{lbl}" }
                            }
                        }
                    }
                }

                div { class: "legal-card", style: "margin-bottom: 0; align-self: start;",
                    h2 { class: "checkout-sec-title", "Order Summary ({s.cart_count()})" }

                    div { class: "checkout-items",
                        for (idx, item) in s.cart.iter().enumerate() {
                            if let Some(prod) = find_product(item.product_id) {
                                div { class: "cart-item",
                                    key: "chk-{idx}-{item.product_id}",
                                    div { class: "cart-item-thumb",
                                        img {
                                            src: "{prod.image}",
                                            alt: "{prod.name}",
                                            class: "cart-photo",
                                        }
                                    }
                                    div { class: "cart-item-info",
                                        div { class: "cart-item-top",
                                            span { class: "cart-item-name", "{prod.name}" }
                                            span { class: "cart-item-price", "{s.format_price(prod.price.saturating_mul(item.quantity))}" }
                                        }
                                        div { class: "cart-item-meta",
                                            span { "{item.color_name}" }
                                            span { "•" }
                                            span { "Size {item.size}" }
                                            span { "•" }
                                            span { "Qty {item.quantity}" }
                                        }
                                    }
                                }
                            }
                        }
                    }

                    div { style: "display: flex; flex-direction: column; gap: 8px; padding-top: 16px; border-top: 1px solid var(--border-subtle);",
                        div { class: "cart-sum-row",
                            span { "Subtotal" }
                            span { "{subtotal_str}" }
                        }
                        div { class: "cart-sum-row",
                            span { "Shipping" }
                            span { "{shipping_label}" }
                        }
                        div { class: "cart-sum-row total",
                            span { "Total ({currency_code})" }
                            span { "{total_str}" }
                        }
                    }

                    button {
                        r#type: "submit",
                        class: "btn-gold",
                        style: "width: 100%; margin-top: 18px; padding: 14px 20px;",
                        "Place Order — {total_str}"
                    }
                }
            }
        }
    }
}

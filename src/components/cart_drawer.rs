use dioxus::prelude::*;

use crate::components::garment_art::GarmentArt;
use crate::state::{find_product, StoreState};
use crate::Route;

/// Slide-over shopping bag drawer with free-shipping bar, quantity steppers,
/// promo code (`LOUIS10`), and direct checkout flow.
#[component]
pub fn CartDrawer() -> Element {
    let mut store = use_context::<Signal<StoreState>>();
    let nav = use_navigator();
    let mut promo_input = use_signal(String::new);
    let mut promo_error = use_signal(|| None::<String>);

    let s = store();
    if !s.cart_open {
        return rsx! {};
    }

    let subtotal = s.subtotal();
    let discount = s.discount();
    let shipping = s.shipping(false);
    let shipping_label = if shipping == 0 {
        "Free".to_string()
    } else {
        s.format_price(shipping)
    };
    let total = s.total(false);
    let free_ship_target = 120u32;
    let remaining = free_ship_target.saturating_sub(subtotal.saturating_sub(discount));
    let subtotal_str = s.format_price(subtotal);
    let discount_str = s.format_price(discount);
    let total_str = s.format_price(total);
    let remaining_str = s.format_price(remaining);
    let currency_code = s.country().currency_code;
    let progress_pct = ((subtotal.saturating_sub(discount) as f64 / free_ship_target as f64)
        * 100.0)
        .clamp(0.0, 100.0);

    let close_drawer = move |_| {
        store.with_mut(|st| st.cart_open = false);
    };

    let apply_promo = move |e: FormEvent| {
        e.prevent_default();
        let code = promo_input().trim().to_uppercase();
        if code == "LOUIS10" {
            store.with_mut(|st| {
                st.promo_applied = true;
                st.toast = Some("Promo LOUIS10 applied (10% off)".to_string());
            });
            promo_error.set(None);
        } else if code.is_empty() {
            promo_error.set(Some("Enter code LOUIS10 for 10% off.".to_string()));
        } else {
            promo_error.set(Some("Invalid code. Try LOUIS10.".to_string()));
        }
    };

    rsx! {
        div { class: "cart-backdrop", onclick: close_drawer }

        aside {
            class: "cart-drawer",
            onclick: move |e| e.stop_propagation(),

            div { class: "cart-header",
                div {
                    h2 { class: "cart-title", "Shopping Bag" }
                    span { class: "cart-count-lbl", "{s.cart_count()} items" }
                }
                button {
                    r#type: "button",
                    class: "pwa-modal-close",
                    title: "Close bag",
                    onclick: close_drawer,
                    svg {
                        width: "18",
                        height: "18",
                        fill: "none",
                        stroke: "currentColor",
                        stroke_width: "2.2",
                        stroke_linecap: "round",
                        stroke_linejoin: "round",
                        view_box: "0 0 24 24",
                        path { d: "M18 6L6 18M6 6l12 12" }
                    }
                }
            }

            // Free shipping progress meter
            if !s.cart.is_empty() {
                div { class: "cart-ship-bar",
                    div { class: "cart-ship-text",
                        if remaining == 0 {
                            "You've unlocked Free Express Shipping"
                        } else {
                            "Add {remaining_str} more for Free Shipping"
                        }
                    }
                    div { class: "cart-ship-track",
                        div { class: "cart-ship-fill", style: "width: {progress_pct:.1}%;" }
                    }
                }
            }

            // Items list
            div { class: "cart-items",
                if s.cart.is_empty() {
                    div { class: "cart-empty",
                        svg {
                            width: "44",
                            height: "44",
                            view_box: "0 0 24 24",
                            fill: "none",
                            stroke: "currentColor",
                            stroke_width: "1.3",
                            style: "opacity: 0.4; margin-bottom: 10px;",
                            path { d: "M6 2L3 6v14a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2V6l-3-4z" }
                            line { x1: "3", y1: "6", x2: "21", y2: "6" }
                            path { d: "M16 10a4 4 0 0 1-8 0" }
                        }
                        h3 { class: "cart-empty-title", "Your bag is empty" }
                        p { class: "cart-empty-desc", "Explore our curated readymade T-shirts, shirts, jeans, and outerwear." }
                        button {
                            r#type: "button",
                            class: "btn-gold",
                            onclick: move |_| {
                                store.with_mut(|st| st.cart_open = false);
                                nav.push(Route::Shop {});
                            },
                            "Browse Collection"
                        }
                    }
                } else {
                    for (idx, item) in s.cart.iter().enumerate() {
                        if let Some(prod) = find_product(item.product_id) {
                            div { class: "cart-item",
                                key: "{item.product_id}-{item.size}-{item.color_name}",
                                div { class: "cart-item-thumb",
                                    GarmentArt {
                                        kind: prod.kind,
                                        primary_hex: item.color_hex.clone(),
                                        accent_hex: "#d4af6a".to_string(),
                                        size: "68px".to_string(),
                                        uid: format!("cart-{idx}-{}", prod.id),
                                    }
                                }

                                div { class: "cart-item-info",
                                    div { class: "cart-item-top",
                                        span { class: "cart-item-name", "{prod.name}" }
                                        span { class: "cart-item-price", "{s.format_price(prod.price * item.quantity)}" }
                                    }
                                    div { class: "cart-item-meta",
                                        span { "{item.color_name}" }
                                        span { "•" }
                                        span { "Size {item.size}" }
                                    }
                                    div { class: "cart-item-actions",
                                        div { class: "qty-stepper",
                                            button {
                                                r#type: "button",
                                                onclick: move |_| {
                                                    store.with_mut(|st| {
                                                        if let Some(it) = st.cart.get_mut(idx) {
                                                            if it.quantity > 1 {
                                                                it.quantity -= 1;
                                                            } else {
                                                                st.cart.remove(idx);
                                                            }
                                                        }
                                                    });
                                                },
                                                "−"
                                            }
                                            span { "{item.quantity}" }
                                            button {
                                                r#type: "button",
                                                onclick: move |_| {
                                                    store.with_mut(|st| {
                                                        if let Some(it) = st.cart.get_mut(idx) {
                                                            it.quantity += 1;
                                                        }
                                                    });
                                                },
                                                "+"
                                            }
                                        }
                                        button {
                                            r#type: "button",
                                            class: "cart-remove-btn",
                                            onclick: move |_| {
                                                store.with_mut(|st| {
                                                    if idx < st.cart.len() {
                                                        st.cart.remove(idx);
                                                    }
                                                });
                                            },
                                            "Remove"
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            // Summary & Checkout footer
            if !s.cart.is_empty() {
                div { class: "cart-footer",
                    form { class: "cart-promo-row", onsubmit: apply_promo,
                        input {
                            class: "auth-input",
                            r#type: "text",
                            placeholder: "Promo code (try LOUIS10)",
                            value: "{promo_input}",
                            oninput: move |e| promo_input.set(e.value()),
                        }
                        button { r#type: "submit", class: "btn-ghost", style: "padding: 10px 16px;", "Apply" }
                    }
                    if let Some(err) = promo_error() {
                        div { style: "font-size: 11px; color: #fda4af; margin-top: -6px;", "{err}" }
                    }

                    div { class: "cart-sum-row",
                        span { "Subtotal" }
                        span { "{subtotal_str}" }
                    }
                    if discount > 0 {
                        div { class: "cart-sum-row discount",
                            span { "Promo (LOUIS10)" }
                            span { "−{discount_str}" }
                        }
                    }
                    div { class: "cart-sum-row",
                        span { "Shipping" }
                        span { "{shipping_label}" }
                    }
                    div { class: "cart-sum-row total",
                        span { "Total ({currency_code})" }
                        span { "{total_str}" }
                    }

                    button {
                        r#type: "button",
                        class: "btn-gold",
                        style: "width: 100%; margin-top: 8px;",
                        onclick: move |_| {
                            store.with_mut(|st| st.cart_open = false);
                            nav.push(Route::Checkout {});
                        },
                        "Proceed to Checkout"
                    }
                }
            }
        }
    }
}

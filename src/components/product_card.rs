#[cfg(target_arch = "wasm32")]
use std::rc::Rc;

use dioxus::prelude::*;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsCast;

use crate::components::state::{add_to_cart, toggle_wishlist, Product, StoreState, SIZES};
use crate::Route;

/// Luxury lazy-loading product card with shimmer skeleton, live color swatch switching,
/// wishlist heart toggle, and quick-add size bar.
#[component]
pub fn ProductCard(product: Product, index: usize) -> Element {
    let store = use_context::<Signal<StoreState>>();
    let nav = use_navigator();
    let mut revealed = use_signal(|| false);
    let mut loaded = use_signal(|| false);
    let mut color_idx = use_signal(|| 0usize);

    let card_id = format!("prod-card-{}-{}", product.id, index);
    #[cfg(target_arch = "wasm32")]
    let cid = card_id.clone();

    #[cfg(target_arch = "wasm32")]
    use_effect(move || {
        let Some(window) = web_sys::window() else {
            revealed.set(true);
            loaded.set(true);
            return;
        };
        let Some(doc) = window.document() else {
            revealed.set(true);
            loaded.set(true);
            return;
        };
        let Some(target) = doc.get_element_by_id(&cid) else {
            revealed.set(true);
            loaded.set(true);
            return;
        };

        let delay_ms = 60 + (index % 4) * 75;
        let cb = Closure::<dyn FnMut(js_sys::Array, web_sys::IntersectionObserver)>::new(
            move |entries: js_sys::Array, observer: web_sys::IntersectionObserver| {
                if let Some(entry_val) = entries.iter().next() {
                    if let Ok(entry) = entry_val.dyn_into::<web_sys::IntersectionObserverEntry>() {
                        if entry.is_intersecting() {
                            if let Ok(mut r) = revealed.try_write() {
                                *r = true;
                            } else {
                                observer.disconnect();
                                return;
                            }
                            let load_cb = Closure::once(move || {
                                if let Ok(mut l) = loaded.try_write() {
                                    *l = true;
                                }
                            });
                            if let Some(win) = web_sys::window() {
                                let _ = win.set_timeout_with_callback_and_timeout_and_arguments_0(
                                    load_cb.as_ref().unchecked_ref(),
                                    delay_ms as i32,
                                );
                            }
                            load_cb.forget();
                            observer.disconnect();
                        }
                    }
                }
            },
        );

        let init = web_sys::IntersectionObserverInit::new();
        init.set_threshold(&JsValue::from_f64(0.08));
        if let Ok(observer) =
            web_sys::IntersectionObserver::new_with_options(cb.as_ref().unchecked_ref(), &init)
        {
            observer.observe(&target);
            cb.forget();
            let _ = Rc::new(observer);
        } else {
            revealed.set(true);
            loaded.set(true);
        }
    });

    #[cfg(not(target_arch = "wasm32"))]
    use_effect(move || {
        revealed.set(true);
        loaded.set(true);
    });

    let active_color = product
        .colors
        .get(color_idx())
        .copied()
        .unwrap_or(product.colors[0]);
    let wishlisted = store().is_wishlisted(product.id);
    let card_class = if revealed() {
        "prod-card revealed"
    } else {
        "prod-card"
    };
    let skel_class = if loaded() {
        "look-card-skeleton hidden"
    } else {
        "look-card-skeleton"
    };
    let price_str = store().format_price(product.price);

    rsx! {
        article {
            id: "{card_id}",
            class: "{card_class}",
            style: "transition-delay: {(index % 4) * 45}ms;",
            onclick: move |_| {
                nav.push(Route::ProductDetail { id: product.id });
            },

            div { class: "prod-media",
                // Badges
                div { class: "prod-badges",
                    if let Some(badge) = product.badge {
                        span { class: "prod-badge", "{badge}" }
                    }
                }

                // Wishlist heart button
                button {
                    r#type: "button",
                    class: if wishlisted { "prod-wish-btn active" } else { "prod-wish-btn" },
                    title: if wishlisted { "Remove from wishlist" } else { "Save to wishlist" },
                    onclick: move |e| {
                        e.stop_propagation();
                        toggle_wishlist(store, product.id);
                    },
                    svg {
                        width: "16",
                        height: "16",
                        view_box: "0 0 24 24",
                        fill: if wishlisted { "currentColor" } else { "none" },
                        stroke: "currentColor",
                        stroke_width: "2",
                        stroke_linecap: "round",
                        stroke_linejoin: "round",
                        path { d: "M20.84 4.61a5.5 5.5 0 0 0-7.78 0L12 5.67l-1.06-1.06a5.5 5.5 0 0 0-7.78 7.78l1.06 1.06L12 21.23l7.78-7.78 1.06-1.06a5.5 5.5 0 0 0 0-7.78z" }
                    }
                }

                div { class: "{skel_class}" }

                if loaded() {
                    div { class: "prod-art-wrap prod-photo-wrap",
                        img {
                            src: "{product.image}",
                            alt: "{product.name}",
                            class: "prod-photo",
                            loading: "lazy",
                            decoding: "async",
                        }
                    }
                }

                // Hover quick-add size bar
                div {
                    class: "prod-quick-add",
                    onclick: move |e| e.stop_propagation(),
                    span { class: "prod-quick-label", "Quick Add" }
                    div { class: "prod-quick-sizes",
                        for sz in SIZES {
                            button {
                                r#type: "button",
                                class: "prod-size-pill",
                                onclick: move |_| {
                                    add_to_cart(
                                        store,
                                        product.id,
                                        sz.to_string(),
                                        active_color.name.to_string(),
                                        active_color.hex.to_string(),
                                        true,
                                    );
                                },
                                "{sz}"
                            }
                        }
                    }
                }
            }

            div { class: "prod-body",
                div { class: "prod-top-row",
                    span { class: "prod-cat", "{product.category.short_label()}" }
                    span {
                        class: "prod-rating",
                        style: "display: inline-flex; align-items: center; gap: 3px;",
                        svg {
                            width: "11",
                            height: "11",
                            view_box: "0 0 24 24",
                            fill: "currentColor",
                            path { d: "M12 2l3.09 6.26L22 9.27l-5 4.87L18.18 22 12 18.56 5.82 22 7 14.14 2 9.27l6.91-1.01L12 2z" }
                        }
                        "{product.rating:.1} ({product.reviews})"
                    }
                }

                h3 { class: "prod-title", "{product.name}" }
                p { class: "prod-subtitle", "{product.subtitle}" }
                div { style: "display: flex; align-items: center; justify-content: flex-end; font-size: 10.5px; margin-bottom: 6px; letter-spacing: 0.05em;",
                    span { style: "color: #fb7185; font-weight: 600;", "Only {product.stock} left" }
                }

                div {
                    style: "display: flex; align-items: center; justify-content: space-between; font-size: 11px; margin-bottom: 6px; color: var(--ink-secondary);",
                    span { style: "letter-spacing: 0.08em; text-transform: uppercase; font-size: 10px; color: var(--ink-muted);", "Color" }
                    span { style: "display: inline-flex; align-items: center; gap: 6px; font-weight: 600; color: var(--ink-primary);",
                        span { style: "width: 8px; height: 8px; border-radius: 50%; background: {active_color.hex}; border: 1px solid rgba(255, 255, 255, 0.4); display: inline-block;" }
                        "{active_color.name}"
                    }
                }

                div { class: "prod-bottom-row",
                    div { class: "prod-price-wrap",
                        span { class: "prod-price", "{price_str}" }
                    }

                    // Live color swatches
                    div {
                        class: "prod-swatches",
                        onclick: move |e| e.stop_propagation(),
                        for (ci, col) in product.colors.iter().enumerate() {
                            button {
                                r#type: "button",
                                class: if color_idx() == ci { "prod-swatch active" } else { "prod-swatch" },
                                title: "{col.name}",
                                style: "background: {col.hex};",
                                onclick: move |_| color_idx.set(ci),
                            }
                        }
                    }
                }
            }
        }
    }
}

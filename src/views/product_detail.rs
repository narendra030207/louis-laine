use dioxus::prelude::*;

use crate::components::garment_art::GarmentArt;
use crate::components::product_card::ProductCard;
use crate::state::{add_to_cart, find_product, toggle_wishlist, StoreState, CATALOG, SIZES};
use crate::Route;

#[component]
pub fn ProductDetail(id: usize) -> Element {
    let store = use_context::<Signal<StoreState>>();
    let nav = use_navigator();
    let mut color_idx = use_signal(|| 0usize);
    let mut selected_size = use_signal(|| "M".to_string());
    let mut show_size_guide = use_signal(|| false);

    // Reset color swatch when product ID changes
    use_effect(move || {
        let _ = id;
        color_idx.set(0);
    });

    let Some(product) = find_product(id) else {
        return rsx! {
            main { class: "shop-page", style: "text-align: center; padding: 120px 24px;",
                h1 { class: "section-title", "Garment Not Found" }
                p { class: "section-desc", style: "margin: 14px auto 24px;", "This piece may have been archived." }
                Link { to: Route::Shop {}, class: "btn-gold", "Back to Shop" }
            }
        };
    };

    let active_color = product
        .colors
        .get(color_idx())
        .copied()
        .unwrap_or(product.colors[0]);
    let wishlisted = store().is_wishlisted(product.id);
    let related: Vec<_> = CATALOG
        .iter()
        .filter(|p| p.id != product.id)
        .take(4)
        .copied()
        .collect();

    let discount_pct = product
        .original_price
        .map(|orig| (((orig - product.price) as f64 / orig as f64) * 100.0).round() as u32);

    let s = store();
    let price_str = s.format_price(product.price);
    let orig_price_str = product.original_price.map(|o| s.format_price(o));
    let free_ship_str = s.format_price(120);
    let currency_code = s.country().currency_code;

    rsx! {
        main { class: "pdp-page",
            div { class: "pdp-breadcrumb",
                Link { to: Route::Home {}, "Home" }
                span { "/" }
                Link { to: Route::ShopCategory { category: product.category.slug().to_string() }, "{product.category.label()}" }
                span { "/" }
                span { style: "color: var(--ink-primary);", "{product.name}" }
            }

            div { class: "pdp-grid",
                // Left: Studio Showcase
                div { class: "pdp-stage",
                    div { class: "prod-badges", style: "top: 20px; left: 20px;",
                        if let Some(badge) = product.badge {
                            span { class: "prod-badge", "{badge}" }
                        }
                        if let Some(pct) = discount_pct {
                            span { class: "prod-badge sale", "Save {pct}%" }
                        }
                    }

                    span { class: "pdp-sku", "{product.sku}" }

                    GarmentArt {
                        kind: product.kind,
                        primary_hex: active_color.hex.to_string(),
                        accent_hex: active_color.accent.to_string(),
                        size: "380px".to_string(),
                        uid: format!("pdp-{}-{}", product.id, color_idx()),
                    }
                }

                // Right: Purchase Column
                div { class: "pdp-info",
                    div { class: "prod-top-row",
                        span { class: "prod-cat", "{product.category.label()}" }
                        span { class: "prod-rating", "★ {product.rating:.1} • {product.reviews} reviews" }
                    }

                    h1 { class: "pdp-title", "{product.name}" }
                    p { class: "pdp-subtitle", "{product.subtitle}" }

                    div { class: "pdp-price-row",
                        span { class: "pdp-price", "{price_str}" }
                        if let Some(orig) = orig_price_str {
                            span { class: "pdp-price-orig", "{orig}" }
                        }
                        span { class: "pdp-tax-note", "{currency_code} • Free shipping over {free_ship_str}" }
                    }

                    p { class: "pdp-desc", "{product.description}" }

                    // Color Picker
                    div { class: "pdp-group",
                        div { class: "pdp-group-head",
                            span { "Color" }
                            strong { "{active_color.name}" }
                        }
                        div { class: "pdp-colors",
                            for (ci, col) in product.colors.iter().enumerate() {
                                button {
                                    r#type: "button",
                                    class: if color_idx() == ci { "pdp-color-btn active" } else { "pdp-color-btn" },
                                    onclick: move |_| color_idx.set(ci),
                                    span { class: "pdp-color-dot", style: "background: {col.hex};" }
                                    span { "{col.name}" }
                                }
                            }
                        }
                    }

                    // Size Picker
                    div { class: "pdp-group",
                        div { class: "pdp-group-head",
                            span { "Select Size" }
                            button {
                                r#type: "button",
                                class: "pdp-size-guide-link",
                                onclick: move |_| show_size_guide.set(!show_size_guide()),
                                if show_size_guide() { "Hide Size Guide" } else { "Size Guide" }
                            }
                        }
                        div { class: "pdp-sizes",
                            for sz in SIZES {
                                button {
                                    r#type: "button",
                                    class: if selected_size() == sz { "pdp-size-btn active" } else { "pdp-size-btn" },
                                    onclick: move |_| selected_size.set(sz.to_string()),
                                    "{sz}"
                                }
                            }
                        }
                        if show_size_guide() {
                            div { class: "pdp-size-table",
                                div { class: "pdp-size-row head",
                                    span { "Size" }
                                    span { "Chest (in)" }
                                    span { "Waist (in)" }
                                }
                                for (sz, ch, wa) in [
                                    ("XS", "34–36", "28–29"),
                                    ("S", "36–38", "30–31"),
                                    ("M", "38–40", "32–33"),
                                    ("L", "40–42", "34–35"),
                                    ("XL", "42–44", "36–38"),
                                    ("XXL", "44–47", "39–41"),
                                ] {
                                    div { class: "pdp-size-row",
                                        span { "{sz}" }
                                        span { "{ch}" }
                                        span { "{wa}" }
                                    }
                                }
                            }
                        }
                    }

                    // Primary Actions
                    div { class: "pdp-actions",
                        button {
                            r#type: "button",
                            class: "btn-gold",
                            style: "flex: 1;",
                            onclick: move |_| {
                                add_to_cart(
                                    store,
                                    product.id,
                                    selected_size(),
                                    active_color.name.to_string(),
                                    active_color.hex.to_string(),
                                    true,
                                );
                            },
                            "Add to Bag — {price_str}"
                        }
                        button {
                            r#type: "button",
                            class: "btn-ghost",
                            onclick: move |_| {
                                add_to_cart(
                                    store,
                                    product.id,
                                    selected_size(),
                                    active_color.name.to_string(),
                                    active_color.hex.to_string(),
                                    false,
                                );
                                nav.push(Route::Checkout {});
                            },
                            "Buy Now"
                        }
                        button {
                            r#type: "button",
                            class: if wishlisted { "pdp-wish-btn active" } else { "pdp-wish-btn" },
                            title: if wishlisted { "Remove from wishlist" } else { "Save to wishlist" },
                            onclick: move |_| toggle_wishlist(store, product.id),
                            svg {
                                width: "18",
                                height: "18",
                                view_box: "0 0 24 24",
                                fill: if wishlisted { "currentColor" } else { "none" },
                                stroke: "currentColor",
                                stroke_width: "2",
                                path { d: "M20.84 4.61a5.5 5.5 0 0 0-7.78 0L12 5.67l-1.06-1.06a5.5 5.5 0 0 0-7.78 7.78l1.06 1.06L12 21.23l7.78-7.78 1.06-1.06a5.5 5.5 0 0 0 0-7.78z" }
                            }
                        }
                    }

                    // Specs Card
                    div { class: "pdp-specs",
                        div { class: "pdp-spec-row",
                            span { class: "pdp-spec-lbl", "Fabric" }
                            span { class: "pdp-spec-val", "{product.fabric}" }
                        }
                        div { class: "pdp-spec-row",
                            span { class: "pdp-spec-lbl", "Fit" }
                            span { class: "pdp-spec-val", "{product.fit}" }
                        }
                        div { class: "pdp-spec-row",
                            span { class: "pdp-spec-lbl", "Care" }
                            span { class: "pdp-spec-val", "{product.care}" }
                        }
                    }
                }
            }

            // Related Pieces
            section { style: "margin-top: 72px;",
                div { class: "section-header",
                    div {
                        div { class: "section-eyebrow", "Complete the Look" }
                        h2 { class: "section-title", "You May Also Like" }
                    }
                }
                div { class: "prod-grid",
                    for (idx, p) in related.into_iter().enumerate() {
                        ProductCard {
                            key: "rel-{p.id}",
                            product: p,
                            index: idx,
                        }
                    }
                }
            }
        }
    }
}

use dioxus::prelude::*;

use crate::components::product_card::ProductCard;
use crate::components::state::{
    add_to_cart, find_product, toggle_wishlist, StoreState, CATALOG, SIZES,
};
use crate::Route;

#[component]
pub fn ProductDetail(id: usize) -> Element {
    let store = use_context::<Signal<StoreState>>();
    let nav = use_navigator();
    let mut prev_id = use_signal(|| id);
    let mut color_idx = use_signal(|| 0usize);
    let mut selected_size = use_signal(|| "M".to_string());
    let mut show_size_guide = use_signal(|| false);

    if *prev_id.peek() != id {
        prev_id.set(id);
        color_idx.set(0);
        selected_size.set("M".to_string());
        show_size_guide.set(false);
    }

    let Some(product) = find_product(id) else {
        return rsx! {
            main { class: "shop-page", style: "text-align: center; padding: 120px 24px;",
                h1 { class: "section-title", "Garment Not Found" }
                p { class: "section-desc", style: "margin: 14px auto 24px;", "This piece may have been archived." }
                Link { to: Route::CategoryPage {}, class: "btn-gold", "Back to Categories" }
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

    let s = store();
    let price_str = s.format_price(product.price);
    let currency_code = s.active_currency_code();

    rsx! {
        main { class: "pdp-page",
            div { class: "pdp-breadcrumb",
                Link { to: Route::Home {}, "Home" }
                span { "/" }
                Link { to: Route::CategoryFilter { category: product.category.slug().to_string() }, "{product.category.label()}" }
                span { "/" }
                span { style: "color: var(--ink-primary);", "{product.name}" }
            }

            div { class: "pdp-grid",
                div { class: "pdp-stage",
                    div { class: "prod-badges", style: "top: 20px; left: 20px;",
                        if let Some(badge) = product.badge {
                            span { class: "prod-badge", "{badge}" }
                        }
                    }

                    span { class: "pdp-sku", "{product.sku}" }

                    img {
                        src: "{product.image}",
                        alt: "{product.name}",
                        class: "pdp-photo",
                    }
                }

                div { class: "pdp-info",
                    div { class: "prod-top-row",
                        span { class: "prod-cat", "{product.category.label()}" }
                        span {
                            class: "prod-rating",
                            style: "display: inline-flex; align-items: center; gap: 4px;",
                            svg {
                                width: "12",
                                height: "12",
                                view_box: "0 0 24 24",
                                fill: "currentColor",
                                path { d: "M12 2l3.09 6.26L22 9.27l-5 4.87L18.18 22 12 18.56 5.82 22 7 14.14 2 9.27l6.91-1.01L12 2z" }
                            }
                            "{product.rating:.1} • {product.reviews} reviews"
                        }
                    }

                    h1 { class: "pdp-title", "{product.name}" }
                    p { class: "pdp-subtitle", "{product.subtitle}" }

                    div { class: "pdp-price-row",
                        span { class: "pdp-price", "{price_str}" }
                        span { class: "pdp-tax-note", "{currency_code}" }
                    }
                    div { style: "display: flex; align-items: center; gap: 10px; font-size: 12px; font-weight: 600; color: #fb7185; margin-top: -6px;",
                        span { class: "pill-dot", style: "width: 7px; height: 7px; border-radius: 50%; background: #fb7185; display: inline-block;" }
                        span { "Limited Stock — Only {product.stock} pieces left" }
                    }

                    p { class: "pdp-desc", "{product.description}" }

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
                                div { class: "pdp-size-caption",
                                    span { "LOUIS LAINE Size Chart" }
                                    span { "Inches (in) & Centimeters (cm)" }
                                }
                                div { class: "pdp-size-scroll",
                                    div { class: "pdp-size-row head",
                                        span { "Size" }
                                        span { "Chest" }
                                        span { "Waist" }
                                        span { "Shoulder" }
                                        span { "Length" }
                                    }
                                    for (sz, ch_in, ch_cm, wa_in, wa_cm, sh_in, sh_cm, len_in, len_cm) in [
                                        ("XS", "34–36\"", "86–91 cm", "28–29\"", "71–74 cm", "16.5\"", "42 cm", "26.5\"", "67 cm"),
                                        ("S", "36–38\"", "91–97 cm", "30–31\"", "76–79 cm", "17.5\"", "44.5 cm", "27.5\"", "70 cm"),
                                        ("M", "38–40\"", "97–102 cm", "32–33\"", "81–84 cm", "18.5\"", "47 cm", "28.5\"", "72.5 cm"),
                                        ("L", "40–42\"", "102–107 cm", "34–35\"", "86–89 cm", "19.5\"", "49.5 cm", "29.5\"", "75 cm"),
                                        ("XL", "42–44\"", "107–112 cm", "36–38\"", "91–97 cm", "20.5\"", "52 cm", "30.5\"", "77.5 cm"),
                                        ("XXL", "44–47\"", "112–119 cm", "39–41\"", "99–104 cm", "21.5\"", "54.5 cm", "31.5\"", "80 cm"),
                                    ] {
                                        div {
                                            class: if selected_size() == sz { "pdp-size-row active" } else { "pdp-size-row" },
                                            span { class: "pdp-size-code", "{sz}" }
                                            span { class: "pdp-size-cell",
                                                strong { "{ch_in}" }
                                                small { "{ch_cm}" }
                                            }
                                            span { class: "pdp-size-cell",
                                                strong { "{wa_in}" }
                                                small { "{wa_cm}" }
                                            }
                                            span { class: "pdp-size-cell",
                                                strong { "{sh_in}" }
                                                small { "{sh_cm}" }
                                            }
                                            span { class: "pdp-size-cell",
                                                strong { "{len_in}" }
                                                small { "{len_cm}" }
                                            }
                                        }
                                    }
                                }
                                p { class: "pdp-size-note",
                                    "Measurements show body chest & waist ranges and garment shoulder & length. Between sizes? Choose the larger size for a relaxed luxury drape."
                                }
                            }
                        }
                    }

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

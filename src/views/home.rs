use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::*;

use crate::components::garment_art::GarmentArt;
use crate::components::product_card::ProductCard;
use crate::engine::hero_bg::start_hero_bg;
use crate::state::{add_to_cart, Category, StoreState, CATALOG};
use crate::Route;

#[component]
pub fn Home() -> Element {
    let store = use_context::<Signal<StoreState>>();
    let nav = use_navigator();
    let stop_flag = use_signal(|| Rc::new(RefCell::new(false)));
    let mut hero_color_idx = use_signal(|| 0usize);

    use_effect(move || {
        let flag = stop_flag();
        *flag.borrow_mut() = false;
        start_hero_bg("hero-ambient-canvas".to_string(), flag);
    });

    use_drop(move || {
        *stop_flag().borrow_mut() = true;
    });

    // Featured hero item: Heavyweight Boxy T-Shirt or Atelier Jacket
    let hero_item = &CATALOG[9]; // Atelier Cropped Wool Jacket
    let active_hero_color = hero_item
        .colors
        .get(hero_color_idx())
        .copied()
        .unwrap_or(hero_item.colors[0]);
    let s = store();
    let hero_price_str = s.format_price(hero_item.price);
    let hero_orig_str = hero_item.original_price.map(|o| s.format_price(o));
    let free_ship_str = s.format_price(120);

    let bestsellers: Vec<_> = CATALOG
        .iter()
        .filter(|p| p.badge == Some("Bestseller"))
        .copied()
        .collect();
    let new_arrivals: Vec<_> = CATALOG.iter().take(8).copied().collect();

    rsx! {
        // ─── Editorial Luxury Hero ───
        section { class: "hero-section",
            canvas {
                id: "hero-ambient-canvas",
                class: "hero-bg-canvas",
            }

            div { class: "hero-content",
                div { class: "hero-eyebrow",
                    span { class: "ll-dot-live" }
                    "Ready-to-Wear • Autumn / Winter 2027"
                }

                h1 { class: "hero-title",
                    "Curated "
                    em { "Everyday" }
                    br {}
                    "Luxury."
                }

                p { class: "hero-subtitle",
                    "Discover heavyweight cotton tees, crisp Oxford full-sleeve shirts, Belgian linen half-shirts, Japanese selvedge jeans, and tailored outerwear — crafted to wear straight out of the box."
                }

                div { class: "hero-cta-row",
                    Link { to: Route::Shop {}, class: "btn-gold",
                        "Shop Collection"
                    }
                    Link {
                        to: Route::ProductDetail { id: hero_item.id },
                        class: "btn-ghost",
                        "View Featured Piece"
                    }
                }

                div { class: "hero-metrics",
                    div {
                        div { class: "hero-metric-val", "Free" }
                        div { class: "hero-metric-lbl", "Express Shipping {free_ship_str}+" }
                    }
                    div {
                        div { class: "hero-metric-val", "30-Day" }
                        div { class: "hero-metric-lbl", "Effortless Returns" }
                    }
                    div {
                        div { class: "hero-metric-val", "4.9 ★" }
                        div { class: "hero-metric-lbl", "Verified Reviews" }
                    }
                }
            }

            // Interactive Featured Product Stage
            div { class: "hero-stage hero-product-stage",
                div { class: "hero-prod-badge-row",
                    span { class: "prod-badge", "Featured Drop" }
                    span { class: "prod-rating", "★ {hero_item.rating:.1} ({hero_item.reviews})" }
                }

                div {
                    class: "hero-prod-art",
                    onclick: move |_| {
                        nav.push(Route::ProductDetail { id: hero_item.id });
                    },
                    GarmentArt {
                        kind: hero_item.kind,
                        primary_hex: active_hero_color.hex.to_string(),
                        accent_hex: active_hero_color.accent.to_string(),
                        size: "330px".to_string(),
                        uid: "hero-featured".to_string(),
                    }
                }

                div { class: "hero-prod-bar",
                    div {
                        div { class: "hero-prod-name", "{hero_item.name}" }
                        div { class: "hero-prod-meta",
                            span { class: "prod-price", "{hero_price_str}" }
                            if let Some(orig) = hero_orig_str {
                                span { class: "prod-price-orig", "{orig}" }
                            }
                            span { style: "color: var(--ink-muted); font-size: 11px;", "• {active_hero_color.name}" }
                        }
                    }

                    div { class: "hero-prod-actions",
                        div { class: "prod-swatches",
                            for (ci, col) in hero_item.colors.iter().enumerate() {
                                button {
                                    r#type: "button",
                                    class: if hero_color_idx() == ci { "prod-swatch active" } else { "prod-swatch" },
                                    title: "{col.name}",
                                    style: "background: {col.hex};",
                                    onclick: move |_| hero_color_idx.set(ci),
                                }
                            }
                        }
                        button {
                            r#type: "button",
                            class: "btn-gold",
                            style: "padding: 10px 18px; font-size: 11px;",
                            onclick: move |_| {
                                add_to_cart(
                                    store,
                                    hero_item.id,
                                    "M".to_string(),
                                    active_hero_color.name.to_string(),
                                    active_hero_color.hex.to_string(),
                                    true,
                                );
                            },
                            "Add to Bag"
                        }
                    }
                }
            }
        }

        // ─── Shop by Category Strip ───
        section { class: "section-wrap", style: "padding-bottom: 24px;",
            div { class: "section-header",
                div {
                    div { class: "section-eyebrow", "Browse Readymade Essentials" }
                    h2 { class: "section-title", "Shop by Category" }
                }
                Link { to: Route::Shop {}, class: "btn-ghost", "View All 12 Pieces" }
            }

            div { class: "cat-grid",
                for cat in Category::ALL.iter().skip(1) {
                    {
                        let count = CATALOG.iter().filter(|p| p.category == *cat).count();
                        let sample = CATALOG.iter().find(|p| p.category == *cat).unwrap_or(&CATALOG[0]);
                        let slug = cat.slug();
                        rsx! {
                            Link {
                                to: Route::ShopCategory { category: slug.to_string() },
                                class: "cat-card",
                                div { class: "cat-card-art",
                                    GarmentArt {
                                        kind: sample.kind,
                                        primary_hex: sample.colors[0].hex.to_string(),
                                        accent_hex: sample.colors[0].accent.to_string(),
                                        size: "110px".to_string(),
                                        uid: format!("cat-{slug}"),
                                    }
                                }
                                div { class: "cat-card-name", "{cat.label()}" }
                                div { class: "cat-card-count", "{count} styles" }
                            }
                        }
                    }
                }
            }
        }

        // ─── Bestsellers Row ───
        section { class: "section-wrap",
            div { class: "section-header",
                div {
                    div { class: "section-eyebrow", "Most Loved by Customers" }
                    h2 { class: "section-title", "Signature Bestsellers" }
                }
                p { class: "section-desc",
                    "Hover any piece to quick-add your size, or tap color swatches to preview fabrics live."
                }
            }

            div { class: "prod-grid",
                for (idx, product) in bestsellers.into_iter().enumerate() {
                    ProductCard {
                        key: "best-{product.id}",
                        product,
                        index: idx,
                    }
                }
            }
        }

        // ─── Editorial Promo Banner ───
        section { class: "section-wrap", style: "padding-top: 12px; padding-bottom: 12px;",
            div { class: "promo-banner",
                div {
                    div { class: "section-eyebrow", "Welcome Offer" }
                    h2 { class: "promo-title", "Enjoy 10% off your first order" }
                    p { class: "promo-desc",
                        "Use code "
                        strong { style: "color: var(--gold-bright);", "LOUIS10" }
                        " in your shopping bag or at checkout. Complimentary express shipping on orders over {free_ship_str}."
                    }
                }
                Link { to: Route::Shop {}, class: "btn-gold", "Shop Now" }
            }
        }

        // ─── Full Readymade Preview Grid ───
        section { class: "section-wrap",
            div { class: "section-header",
                div {
                    div { class: "section-eyebrow", "Season Edit" }
                    h2 { class: "section-title", "New Arrivals" }
                }
                Link { to: Route::Shop {}, class: "btn-ghost", "Explore Full Catalog" }
            }

            div { class: "prod-grid",
                for (idx, product) in new_arrivals.into_iter().enumerate() {
                    ProductCard {
                        key: "new-{product.id}",
                        product,
                        index: idx,
                    }
                }
            }
        }

        footer { class: "ll-footer",
            span { "© 2027 LOUIS LAINE — Ready-to-Wear E-Commerce" }
            div { class: "ll-footer-links",
                Link { to: Route::Shop {}, class: "ll-footer-link", "Shop" }
                Link { to: Route::Wishlist {}, class: "ll-footer-link", "Wishlist" }
                Link { to: Route::PrivacyPolicy {}, class: "ll-footer-link", "Privacy Policy" }
                Link { to: Route::Terms {}, class: "ll-footer-link", "Terms & Conditions" }
                Link { to: Route::Login {}, class: "ll-footer-link", "Account" }
            }
        }
    }
}

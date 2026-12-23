use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::*;

use crate::components::auth_prompt::AuthModalSignal;
use crate::components::hero_bg::start_hero_bg;
use crate::components::product_card::ProductCard;
use crate::components::state::{add_to_cart, Category, StoreState, CATALOG};
use crate::Route;

#[component]
pub fn Home() -> Element {
    let store = use_context::<Signal<StoreState>>();
    let mut auth_modal = use_context::<AuthModalSignal>();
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

    let hero_item = &CATALOG[9];
    let active_hero_color = hero_item
        .colors
        .get(hero_color_idx())
        .copied()
        .unwrap_or(hero_item.colors[0]);
    let s = store();
    let hero_price_str = s.format_price(hero_item.price);

    let bestsellers: Vec<_> = CATALOG
        .iter()
        .filter(|p| p.badge == Some("Bestseller"))
        .copied()
        .collect();
    let new_arrivals: Vec<_> = CATALOG.iter().take(8).copied().collect();

    rsx! {
        section { class: "hero-section",
            canvas {
                id: "hero-ambient-canvas",
                class: "hero-bg-canvas",
            }

            div { class: "hero-content",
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
                        div { class: "hero-metric-val", "Limited" }
                        div { class: "hero-metric-lbl", "Small-Batch Drops" }
                    }
                    div {
                        div { class: "hero-metric-val", "30-Day" }
                        div { class: "hero-metric-lbl", "Effortless Returns" }
                    }
                    div {
                        div {
                            class: "hero-metric-val",
                            style: "display: inline-flex; align-items: center; gap: 5px;",
                            "4.5"
                            svg {
                                width: "16",
                                height: "16",
                                view_box: "0 0 24 24",
                                fill: "currentColor",
                                path { d: "M12 2l3.09 6.26L22 9.27l-5 4.87L18.18 22 12 18.56 5.82 22 7 14.14 2 9.27l6.91-1.01L12 2z" }
                            }
                        }
                        div { class: "hero-metric-lbl", "Verified Reviews" }
                    }
                }
            }

            div { class: "hero-stage hero-product-stage",
                div { class: "hero-prod-badge-row",
                    span { class: "prod-badge", "Featured Drop" }
                    span {
                        class: "prod-rating",
                        style: "display: inline-flex; align-items: center; gap: 3px;",
                        svg {
                            width: "12",
                            height: "12",
                            view_box: "0 0 24 24",
                            fill: "currentColor",
                            path { d: "M12 2l3.09 6.26L22 9.27l-5 4.87L18.18 22 12 18.56 5.82 22 7 14.14 2 9.27l6.91-1.01L12 2z" }
                        }
                        "{hero_item.rating:.1} ({hero_item.reviews})"
                    }
                }

                div {
                    class: "hero-prod-art hero-photo-wrap",
                    onclick: move |_| {
                        nav.push(Route::ProductDetail { id: hero_item.id });
                    },
                    img {
                        src: "{hero_item.image}",
                        alt: "{hero_item.name}",
                        class: "hero-prod-photo",
                    }
                }

                div { class: "hero-prod-bar",
                    div {
                        div { class: "hero-prod-name", "{hero_item.name}" }
                        div { class: "hero-prod-meta",
                            span { class: "prod-price", "{hero_price_str}" }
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
                                div { class: "cat-card-art cat-photo-wrap",
                                    img {
                                        src: "{sample.image}",
                                        alt: "{cat.label()}",
                                        class: "cat-photo",
                                        loading: "lazy",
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

        section { class: "section-wrap", style: "padding-top: 12px; padding-bottom: 12px;",
            div { class: "promo-banner",
                div {
                    div { class: "section-eyebrow", "The Atelier Promise" }
                    h2 { class: "promo-title", "Limited Small-Batch Craftsmanship" }
                    p { class: "promo-desc",
                        "Every LOUIS LAINE garment is tailored in numbered small batches from heritage mills for enduring luxury."
                    }
                }
                Link { to: Route::Shop {}, class: "btn-gold", "Shop Now" }
            }
        }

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

        // Verified Client Ratings & Reviews Section
        section { class: "section-wrap ratings-section",
            div { class: "section-header",
                div {
                    div { class: "section-eyebrow", "Client Voices" }
                    h2 { class: "section-title", "Verified Ratings & Reviews" }
                }
                span { class: "ratings-total-pill", "Based on 1,240+ Verified Orders" }
            }

            div { class: "ratings-overview",
                div { class: "ratings-score-block",
                    div { class: "ratings-big-score", "4.5" }
                    div { class: "ratings-stars-row",
                        for _ in 0..4 {
                            svg {
                                width: "18",
                                height: "18",
                                view_box: "0 0 24 24",
                                fill: "currentColor",
                                path { d: "M12 2l3.09 6.26L22 9.27l-5 4.87L18.18 22 12 18.56 5.82 22 7 14.14 2 9.27l6.91-1.01L12 2z" }
                            }
                        }
                        svg {
                            width: "18",
                            height: "18",
                            view_box: "0 0 24 24",
                            fill: "currentColor",
                            style: "opacity: 0.45;",
                            path { d: "M12 2l3.09 6.26L22 9.27l-5 4.87L18.18 22 12 18.56 5.82 22 7 14.14 2 9.27l6.91-1.01L12 2z" }
                        }
                    }
                    div { class: "ratings-score-sub", "Out of 5.0 Stars" }
                }

                div { class: "ratings-bars",
                    for (label, pct) in [("5", 72), ("4", 18), ("3", 6), ("2", 3), ("1", 1)] {
                        div { class: "ratings-bar-row",
                            span { class: "ratings-bar-label", "{label}★" }
                            div { class: "ratings-bar-track",
                                div {
                                    class: "ratings-bar-fill",
                                    style: "width: {pct}%;",
                                }
                            }
                            span { class: "ratings-bar-pct", "{pct}%" }
                        }
                    }
                }
            }

            div { class: "reviews-grid",
                for (author, city, item, quote) in [
                    (
                        "Aarav Mehta",
                        "New Delhi",
                        "Atelier Cropped Wool Jacket",
                        "Impeccable drape and weight. The brushed wool finish feels genuinely bespoke straight out of the garment box.",
                    ),
                    (
                        "Ananya Sharma",
                        "Mumbai",
                        "Oxford Tailored Full-Sleeve Shirt",
                        "Crisp collar roll and zero transparency. Easily the sharpest everyday Oxford shirt in my wardrobe.",
                    ),
                    (
                        "Rohan Kapoor",
                        "Bengaluru",
                        "Heavyweight Boxy T-Shirt",
                        "Dense 280 GSM cotton that holds its boxy silhouette wash after wash. Fast, complimentary delivery too.",
                    ),
                ] {
                    article { class: "review-card",
                        div { class: "review-card-top",
                            div { class: "review-stars",
                                for _ in 0..5 {
                                    svg {
                                        width: "13",
                                        height: "13",
                                        view_box: "0 0 24 24",
                                        fill: "currentColor",
                                        path { d: "M12 2l3.09 6.26L22 9.27l-5 4.87L18.18 22 12 18.56 5.82 22 7 14.14 2 9.27l6.91-1.01L12 2z" }
                                    }
                                }
                            }
                            span { class: "review-verified", "Verified Buyer" }
                        }
                        p { class: "review-quote", "\"{quote}\"" }
                        div { class: "review-meta",
                            span { class: "review-author", "{author} • {city}" }
                            span { class: "review-item", "{item}" }
                        }
                    }
                }
            }
        }

        // Get it on Google Play section — rendered ONLY on Web (hidden inside mobile WebView app)
        if cfg!(target_arch = "wasm32") {
            section { class: "section-wrap play-store-section",
                div { class: "play-store-banner",
                    div { class: "play-store-copy",
                        div { class: "section-eyebrow", "Mobile App" }
                        h2 { class: "play-store-title", "Shop LOUIS LAINE on Android" }
                        p { class: "play-store-desc",
                            "Get instant access to numbered small-batch drops, saved wishlist pieces, and effortless checkout on your phone."
                        }
                    }
                    a {
                        href: "https://play.google.com/store/apps/details?id=com.louislaine",
                        target: "_blank",
                        rel: "noopener noreferrer",
                        class: "play-store-badge",
                        aria_label: "Get it on Google Play",
                        svg {
                            width: "26",
                            height: "26",
                            view_box: "0 0 512 512",
                            path { d: "M325.3 234.3L104.6 13l280.8 161.2-60.1 60.1z", fill: "#34A853" }
                            path { d: "M47 0C34 6.8 25.3 19.2 25.3 35.3v441.3c0 16.1 8.7 28.5 21.7 35.3l256.6-256L47 0z", fill: "#4285F4" }
                            path { d: "M472.2 225.6l-58.9-34.1-65.7 64.5 65.7 64.5 60.1-34.1c18-14.3 18-46.5-1.2-60.8z", fill: "#FBBC04" }
                            path { d: "M104.6 499l280.8-161.2-60.1-60.1L104.6 499z", fill: "#EA4335" }
                        }
                        div { class: "play-store-badge-text",
                            span { class: "play-store-badge-sub", "GET IT ON" }
                            span { class: "play-store-badge-main", "Google Play" }
                        }
                    }
                }
            }
        }

        footer { class: "ll-footer",
            span { "© 2027 LOUIS LAINE — Ready-to-Wear E-Commerce" }
            div { class: "ll-footer-links",
                Link { to: Route::Shop {}, class: "ll-footer-link", "Shop" }
                Link { to: Route::Wishlist {}, class: "ll-footer-link", "Wishlist" }
                Link { to: Route::Contact {}, class: "ll-footer-link", "Contact" }
                Link { to: Route::PrivacyPolicy {}, class: "ll-footer-link", "Privacy Policy" }
                Link { to: Route::Terms {}, class: "ll-footer-link", "Terms & Conditions" }
                button {
                    r#type: "button",
                    class: "ll-footer-link",
                    style: "background: none; border: none; padding: 0; font: inherit; cursor: pointer;",
                    onclick: move |_| auth_modal.0.set(true),
                    "Account"
                }
            }
        }
    }
}

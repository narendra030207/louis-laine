use dioxus::prelude::*;

use crate::components::product_card::ProductCard;
use crate::state::{Category, CATALOG};
use crate::Route;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SortMode {
    Featured,
    PriceLow,
    PriceHigh,
    TopRated,
}

#[component]
pub fn Shop() -> Element {
    rsx! {
        ShopContent { initial_slug: "all".to_string() }
    }
}

#[component]
pub fn ShopCategory(category: String) -> Element {
    rsx! {
        ShopContent { initial_slug: category }
    }
}

#[component]
fn ShopContent(initial_slug: String) -> Element {
    let parse_cat = |slug: &str| {
        Category::ALL
            .into_iter()
            .find(|c| c.slug() == slug)
            .unwrap_or(Category::All)
    };

    let mut active_cat = use_signal(|| parse_cat(&initial_slug));
    let mut search_query = use_signal(String::new);
    let mut sort_mode = use_signal(|| SortMode::Featured);

    // Sync if navigated to a different category slug
    use_effect(move || {
        active_cat.set(parse_cat(&initial_slug));
    });

    let q = search_query().trim().to_lowercase();
    let cat = active_cat();

    let mut items: Vec<_> = CATALOG
        .iter()
        .filter(|p| cat == Category::All || p.category == cat)
        .filter(|p| {
            q.is_empty()
                || p.name.to_lowercase().contains(&q)
                || p.subtitle.to_lowercase().contains(&q)
                || p.category.label().to_lowercase().contains(&q)
                || p.fabric.to_lowercase().contains(&q)
        })
        .copied()
        .collect();

    match sort_mode() {
        SortMode::Featured => {}
        SortMode::PriceLow => items.sort_by_key(|p| p.price),
        SortMode::PriceHigh => items.sort_by_key(|p| std::cmp::Reverse(p.price)),
        SortMode::TopRated => {
            items.sort_by(|a, b| b.rating.total_cmp(&a.rating));
        }
    }

    rsx! {
        main { class: "shop-page",
            header { class: "shop-header",
                div {
                    div { class: "section-eyebrow", "LOUIS LAINE • Ready-to-Wear" }
                    h1 { class: "section-title", "{cat.label()}" }
                }

                div { class: "shop-controls",
                    div { class: "shop-search-wrap",
                        svg {
                            width: "16",
                            height: "16",
                            view_box: "0 0 24 24",
                            fill: "none",
                            stroke: "currentColor",
                            stroke_width: "2",
                            class: "shop-search-icon",
                            circle { cx: "11", cy: "11", r: "8" }
                            line { x1: "21", y1: "21", x2: "16.65", y2: "16.65" }
                        }
                        input {
                            class: "auth-input shop-search-input",
                            r#type: "text",
                            placeholder: "Search t-shirts, shirts, jeans...",
                            value: "{search_query}",
                            oninput: move |e| search_query.set(e.value()),
                        }
                    }

                    select {
                        class: "shop-sort",
                        onchange: move |e| {
                            let mode = match e.value().as_str() {
                                "low" => SortMode::PriceLow,
                                "high" => SortMode::PriceHigh,
                                "rating" => SortMode::TopRated,
                                _ => SortMode::Featured,
                            };
                            sort_mode.set(mode);
                        },
                        option { value: "featured", "Sort: Featured" }
                        option { value: "low", "Price: Low to High" }
                        option { value: "high", "Price: High to Low" }
                        option { value: "rating", "Top Rated" }
                    }
                }
            }

            // Category Filter Chips
            div { class: "shop-filter-strip",
                for c in Category::ALL {
                    button {
                        r#type: "button",
                        class: if active_cat() == c { "btn-chip active" } else { "btn-chip" },
                        onclick: move |_| active_cat.set(c),
                        "{c.label()}"
                    }
                }
                span { class: "shop-count", "{items.len()} styles" }
            }

            if items.is_empty() {
                div { class: "cart-empty", style: "padding: 80px 20px;",
                    h3 { class: "cart-empty-title", "No matching garments" }
                    p { class: "cart-empty-desc", "Try clearing your search or choosing another category." }
                    button {
                        r#type: "button",
                        class: "btn-gold",
                        onclick: move |_| {
                            search_query.set(String::new());
                            active_cat.set(Category::All);
                        },
                        "Reset Filters"
                    }
                }
            } else {
                div { class: "prod-grid",
                    for (idx, product) in items.into_iter().enumerate() {
                        ProductCard {
                            key: "shop-{product.id}",
                            product,
                            index: idx,
                        }
                    }
                }
            }
        }

        footer { class: "ll-footer",
            span { "© 2027 LOUIS LAINE — Ready-to-Wear E-Commerce" }
            div { class: "ll-footer-links",
                Link { to: Route::PrivacyPolicy {}, class: "ll-footer-link", "Privacy Policy" }
                Link { to: Route::Terms {}, class: "ll-footer-link", "Terms & Conditions" }
                Link { to: Route::Login {}, class: "ll-footer-link", "Account" }
            }
        }
    }
}

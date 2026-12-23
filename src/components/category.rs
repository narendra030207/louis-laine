use dioxus::prelude::*;

use crate::components::auth_prompt::AuthModalSignal;
use crate::components::product_card::ProductCard;
use crate::components::state::{Audience, Category, CATALOG};
use crate::Route;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SortMode {
    Featured,
    PriceLow,
    PriceHigh,
    TopRated,
}

impl SortMode {
    const ALL: [SortMode; 4] = [
        SortMode::Featured,
        SortMode::PriceLow,
        SortMode::PriceHigh,
        SortMode::TopRated,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::Featured => "Featured",
            Self::PriceLow => "Price: Low to High",
            Self::PriceHigh => "Price: High to Low",
            Self::TopRated => "Top Rated",
        }
    }
}

#[component]
pub fn CategoryPage() -> Element {
    rsx! {
        CategoryContent { initial_slug: "all".to_string() }
    }
}

#[component]
pub fn CategoryFilter(category: String) -> Element {
    rsx! {
        CategoryContent { initial_slug: category }
    }
}

#[component]
fn CategoryContent(initial_slug: String) -> Element {
    let parse_cat = |slug: &str| {
        Category::ALL
            .into_iter()
            .find(|c| c.slug() == slug)
            .unwrap_or(Category::All)
    };
    let parse_aud = |slug: &str| {
        Audience::ALL
            .into_iter()
            .find(|a| a.slug() == slug)
            .unwrap_or(Audience::All)
    };

    let mut active_aud = use_signal(|| parse_aud(&initial_slug));
    let mut active_cat = use_signal(|| parse_cat(&initial_slug));
    let mut search_query = use_signal(String::new);
    let mut sort_mode = use_signal(|| SortMode::Featured);
    let mut sort_open = use_signal(|| false);
    let mut auth_modal = use_context::<AuthModalSignal>();

    use_effect(move || {
        active_aud.set(parse_aud(&initial_slug));
        active_cat.set(parse_cat(&initial_slug));
    });

    let q = search_query().trim().to_lowercase();
    let aud = active_aud();
    let cat = active_cat();

    let mut items: Vec<_> = CATALOG
        .iter()
        .filter(|p| p.matches_audience(aud))
        .filter(|p| cat == Category::All || p.category == cat)
        .filter(|p| {
            q.is_empty()
                || p.name.to_lowercase().contains(&q)
                || p.subtitle.to_lowercase().contains(&q)
                || p.category.label().to_lowercase().contains(&q)
                || p.category.short_label().to_lowercase().contains(&q)
                || p.fabric.to_lowercase().contains(&q)
                || p.sku.to_lowercase().contains(&q)
                || p.description.to_lowercase().contains(&q)
                || p.colors.iter().any(|c| c.name.to_lowercase().contains(&q))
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
        main {
            class: "shop-page",
            onclick: move |_| sort_open.set(false),
            header { class: "shop-header",
                div { class: "shop-controls",
                    form {
                        class: "shop-search-wrap",
                        onsubmit: move |e: FormEvent| {
                            e.prevent_default();
                            let trimmed = search_query().trim().to_string();
                            search_query.set(trimmed);
                            if search_query().trim().is_empty() {
                                let _ = document::eval(
                                    "const el = document.getElementById('shop-search-input'); if (el) el.focus();"
                                );
                            }
                        },
                        button {
                            r#type: "submit",
                            class: "shop-search-btn",
                            title: "Search",
                            aria_label: "Search",
                            svg {
                                width: "16",
                                height: "16",
                                view_box: "0 0 24 24",
                                fill: "none",
                                stroke: "currentColor",
                                stroke_width: "2",
                                circle { cx: "11", cy: "11", r: "8" }
                                line { x1: "21", y1: "21", x2: "16.65", y2: "16.65" }
                            }
                        }
                        input {
                            id: "shop-search-input",
                            class: "auth-input shop-search-input",
                            r#type: "text",
                            placeholder: "Search men, women, children, shirts...",
                            value: "{search_query}",
                            oninput: move |e| search_query.set(e.value()),
                        }
                        if !search_query().is_empty() {
                            button {
                                r#type: "button",
                                class: "shop-search-clear",
                                title: "Clear search",
                                aria_label: "Clear search",
                                onclick: move |_| {
                                    search_query.set(String::new());
                                    let _ = document::eval(
                                        "const el = document.getElementById('shop-search-input'); if (el) el.focus();"
                                    );
                                },
                                "×"
                            }
                        }
                    }

                    div {
                        class: "md3-select-field shop-sort-field",
                        style: "margin-top: 0;",
                        onclick: move |e| e.stop_propagation(),

                        span {
                            class: if sort_open() { "md3-outlined-label focused" } else { "md3-outlined-label" },
                            "Sort by"
                        }

                        button {
                            r#type: "button",
                            class: if sort_open() { "md3-outlined-select md3-menu-trigger open" } else { "md3-outlined-select md3-menu-trigger" },
                            style: "height: 44px; font-size: 13.5px;",
                            aria_haspopup: "listbox",
                            aria_expanded: if sort_open() { "true" } else { "false" },
                            onclick: move |_| sort_open.set(!sort_open()),
                            span { class: "md3-menu-trigger-text", "{sort_mode().label()}" }
                            svg {
                                class: if sort_open() { "md3-select-arrow open" } else { "md3-select-arrow" },
                                width: "20",
                                height: "20",
                                view_box: "0 0 24 24",
                                fill: "currentColor",
                                path { d: "M7 10l5 5 5-5z" }
                            }
                        }

                        if sort_open() {
                            div {
                                class: "md3-menu-surface",
                                role: "listbox",
                                aria_label: "Sort by",
                                for mode in SortMode::ALL {
                                    {
                                        let is_selected = sort_mode() == mode;
                                        rsx! {
                                            button {
                                                r#type: "button",
                                                role: "option",
                                                aria_selected: if is_selected { "true" } else { "false" },
                                                class: if is_selected { "md3-menu-item selected" } else { "md3-menu-item" },
                                                onclick: move |_| {
                                                    sort_mode.set(mode);
                                                    sort_open.set(false);
                                                },
                                                span { "{mode.label()}" }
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
            }

            // Department / Audience filter row (Men, Women, Children, Adults)
            div { class: "shop-filter-strip", style: "margin-bottom: 10px;",
                for a in Audience::ALL {
                    button {
                        r#type: "button",
                        class: if active_aud() == a { "btn-chip active" } else { "btn-chip" },
                        onclick: move |_| active_aud.set(a),
                        "{a.label()}"
                    }
                }
            }

            // Garment category filter row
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
                            active_aud.set(Audience::All);
                            active_cat.set(Category::All);
                        },
                        "Reset Filters"
                    }
                }
            } else {
                div { class: "prod-grid",
                    for (idx, product) in items.into_iter().enumerate() {
                        ProductCard {
                            key: "cat-{product.id}",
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

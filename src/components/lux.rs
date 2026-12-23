use dioxus::prelude::*;

use crate::components::auth_prompt::AuthModalSignal;
use crate::components::product_card::ProductCard;
use crate::components::state::{Category, CATALOG};
use crate::Route;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LuxFilter {
    All,
    Outerwear,
    Bottoms,
    Knitwear,
}

impl LuxFilter {
    const ALL: [LuxFilter; 4] = [
        LuxFilter::All,
        LuxFilter::Outerwear,
        LuxFilter::Bottoms,
        LuxFilter::Knitwear,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::All => "All Lux",
            Self::Outerwear => "Outerwear & Tailoring",
            Self::Bottoms => "Denim & Trousers",
            Self::Knitwear => "Fine Knitwear",
        }
    }
}

/// Curated luxury products showcase (`/lux`).
#[component]
pub fn Lux() -> Element {
    let mut filter = use_signal(|| LuxFilter::All);
    let mut auth_modal = use_context::<AuthModalSignal>();

    let mut items: Vec<_> = CATALOG
        .iter()
        .filter(|p| p.is_lux())
        .filter(|p| match filter() {
            LuxFilter::All => true,
            LuxFilter::Outerwear => matches!(p.category, Category::Jackets | Category::FullShirts),
            LuxFilter::Bottoms => matches!(p.category, Category::Jeans | Category::Trousers),
            LuxFilter::Knitwear => matches!(p.category, Category::Knitwear | Category::HalfShirts),
        })
        .copied()
        .collect();

    items.sort_by_key(|p| std::cmp::Reverse(p.price));

    rsx! {
        main { class: "shop-page",
            section { class: "ll-section", style: "padding-top: 12px; padding-bottom: 16px;",
                div { class: "ll-section-header", style: "margin-bottom: 18px;",
                    div {
                        div { class: "ll-eyebrow", style: "margin-bottom: 8px;",
                            span { class: "ll-eyebrow-dot" }
                            "Atelier Reserve • Limited Luxury"
                        }
                        h1 { class: "ll-section-title", "LOUIS LAINE Lux" }
                        p { class: "ll-section-sub",
                            "Reserve-grade Italian wool, Japanese selvedge denim, and heavyweight couture silhouettes crafted in small numbered runs."
                        }
                    }
                }

                div { class: "shop-filter-strip", style: "margin-bottom: 6px;",
                    for f in LuxFilter::ALL {
                        button {
                            r#type: "button",
                            class: if filter() == f { "btn-chip active" } else { "btn-chip" },
                            onclick: move |_| filter.set(f),
                            "{f.label()}"
                        }
                    }
                    span { class: "shop-count", "{items.len()} luxury pieces" }
                }
            }

            if items.is_empty() {
                div { class: "cart-empty", style: "padding: 64px 20px;",
                    h3 { class: "cart-empty-title", "No pieces in this filter" }
                    p { class: "cart-empty-desc", "Explore all reserve luxury pieces." }
                    button {
                        r#type: "button",
                        class: "btn-gold",
                        onclick: move |_| filter.set(LuxFilter::All),
                        "View All Lux"
                    }
                }
            } else {
                div { class: "prod-grid",
                    for (idx, product) in items.into_iter().enumerate() {
                        ProductCard {
                            key: "lux-{product.id}",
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

use dioxus::prelude::*;

use crate::components::auth_prompt::AuthModalSignal;
use crate::components::product_card::ProductCard;
use crate::components::state::{Category, Product, CATALOG};
use crate::Route;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TrendEdit {
    All,
    Street,
    Tailored,
    Resort,
}

impl TrendEdit {
    const ALL: [TrendEdit; 4] = [
        TrendEdit::All,
        TrendEdit::Street,
        TrendEdit::Tailored,
        TrendEdit::Resort,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::All => "Trending Now",
            Self::Street => "Heavyweight Street",
            Self::Tailored => "Quiet Tailoring",
            Self::Resort => "Breezy Linen & Knit",
        }
    }

    fn matches(self, p: &Product) -> bool {
        match self {
            Self::All => true,
            Self::Street => matches!(
                p.category,
                Category::TShirts | Category::Knitwear | Category::Jeans
            ),
            Self::Tailored => matches!(
                p.category,
                Category::Jackets | Category::Trousers | Category::FullShirts
            ),
            Self::Resort => matches!(
                p.category,
                Category::HalfShirts | Category::TShirts | Category::Knitwear
            ),
        }
    }
}

/// Trending silhouettes & seasonal luxury highlights (`/trends`).
#[component]
pub fn Trends() -> Element {
    let mut active_edit = use_signal(|| TrendEdit::All);
    let mut auth_modal = use_context::<AuthModalSignal>();

    let mut items: Vec<&Product> = CATALOG
        .iter()
        .filter(|p| active_edit().matches(p))
        .collect();

    // Rank highest demand / rating first
    items.sort_by(|a, b| {
        let score_a = (a.rating as f64) * (a.reviews as f64);
        let score_b = (b.rating as f64) * (b.reviews as f64);
        score_b.total_cmp(&score_a)
    });

    rsx! {
        main { class: "shop-page",
            div { class: "shop-filter-strip", style: "margin-bottom: 18px;",
                for edit in TrendEdit::ALL {
                    button {
                        r#type: "button",
                        class: if active_edit() == edit { "btn-chip active" } else { "btn-chip" },
                        onclick: move |_| active_edit.set(edit),
                        "{edit.label()}"
                    }
                }
                span { class: "shop-count", "{items.len()} trending" }
            }

            div { class: "prod-grid",
                for (idx, product) in items.into_iter().copied().enumerate() {
                    ProductCard {
                        key: "trend-{product.id}",
                        product,
                        index: idx,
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

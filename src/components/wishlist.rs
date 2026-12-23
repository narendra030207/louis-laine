use dioxus::prelude::*;

use crate::components::product_card::ProductCard;
use crate::components::state::{StoreState, CATALOG};
use crate::Route;

#[component]
pub fn Wishlist() -> Element {
    let store = use_context::<Signal<StoreState>>();
    let saved_ids = store().wishlist;
    let items: Vec<_> = CATALOG
        .iter()
        .filter(|p| saved_ids.contains(&p.id))
        .copied()
        .collect();

    rsx! {
        main { class: "shop-page",
            header { class: "shop-header",
                div {
                    div { class: "section-eyebrow", "Saved Pieces" }
                    h1 { class: "section-title", "Your Wishlist" }
                }
                span { class: "shop-count", "{items.len()} saved" }
            }

            if items.is_empty() {
                div { class: "cart-empty", style: "padding: 80px 20px;",
                    h3 { class: "cart-empty-title", "No saved favorites yet" }
                    p { class: "cart-empty-desc", "Tap the heart icon on any T-shirt, shirt, jeans, or jacket to save it here." }
                    Link { to: Route::CategoryPage {}, class: "btn-gold", "Explore Collection" }
                }
            } else {
                div { class: "prod-grid",
                    for (idx, product) in items.into_iter().enumerate() {
                        ProductCard {
                            key: "wish-{product.id}",
                            product,
                            index: idx,
                        }
                    }
                }
            }
        }
    }
}

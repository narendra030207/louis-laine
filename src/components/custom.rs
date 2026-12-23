use dioxus::prelude::*;

use crate::components::auth_prompt::AuthModalSignal;
use crate::components::product_card::ProductCard;
use crate::components::state::{Audience, Category, Product, CATALOG};
use crate::Route;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gender {
    Male,
    Female,
}

impl Gender {
    const ALL: [Gender; 2] = [Gender::Male, Gender::Female];

    fn label(self) -> &'static str {
        match self {
            Self::Male => "Male",
            Self::Female => "Female",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AgeGroup {
    Child,
    Teen,
    YoungAdult,
    Adult,
    Mature,
}

impl AgeGroup {
    const ALL: [AgeGroup; 5] = [
        AgeGroup::Child,
        AgeGroup::Teen,
        AgeGroup::YoungAdult,
        AgeGroup::Adult,
        AgeGroup::Mature,
    ];

    fn label(self, gender: Gender) -> &'static str {
        match (self, gender) {
            (Self::Child, Gender::Male) => "Boys (4–12 yrs)",
            (Self::Child, Gender::Female) => "Girls (4–12 yrs)",
            (Self::Teen, _) => "Teen (13–19 yrs)",
            (Self::YoungAdult, _) => "Young Adult (20–35 yrs)",
            (Self::Adult, _) => "Adult (36–55 yrs)",
            (Self::Mature, _) => "Mature (55+ yrs)",
        }
    }

    fn audience(self, gender: Gender) -> Audience {
        match self {
            Self::Child => Audience::Children,
            _ => match gender {
                Gender::Male => Audience::Men,
                Gender::Female => Audience::Women,
            },
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkinTone {
    Fair,
    Wheatish,
    Dark,
}

impl SkinTone {
    const ALL: [SkinTone; 3] = [SkinTone::Fair, SkinTone::Wheatish, SkinTone::Dark];

    fn label(self) -> &'static str {
        match self {
            Self::Fair => "Fair",
            Self::Wheatish => "Wheatish",
            Self::Dark => "Dark",
        }
    }

    fn swatch(self) -> &'static str {
        match self {
            Self::Fair => "#f4d4be",
            Self::Wheatish => "#c98f65",
            Self::Dark => "#74442b",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BodyFit {
    Thin,
    Healthy,
    Plus,
}

impl BodyFit {
    const ALL: [BodyFit; 3] = [BodyFit::Thin, BodyFit::Healthy, BodyFit::Plus];

    fn label(self) -> &'static str {
        match self {
            Self::Thin => "Thin",
            Self::Healthy => "Healthy",
            Self::Plus => "Fat / Broad",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GarmentPref {
    All,
    TShirts,
    Shirts,
    Bottoms,
    Outerwear,
}

impl GarmentPref {
    const ALL: [GarmentPref; 5] = [
        GarmentPref::All,
        GarmentPref::TShirts,
        GarmentPref::Shirts,
        GarmentPref::Bottoms,
        GarmentPref::Outerwear,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::All => "All Clothes",
            Self::TShirts => "T-Shirts",
            Self::Shirts => "Half & Full Shirts",
            Self::Bottoms => "Jeans & Trousers",
            Self::Outerwear => "Jackets & Knitwear",
        }
    }

    fn matches(self, cat: Category) -> bool {
        match self {
            Self::All => true,
            Self::TShirts => cat == Category::TShirts,
            Self::Shirts => matches!(cat, Category::HalfShirts | Category::FullShirts),
            Self::Bottoms => matches!(cat, Category::Jeans | Category::Trousers),
            Self::Outerwear => matches!(cat, Category::Jackets | Category::Knitwear),
        }
    }
}

/// Session-scoped Custom Style state (persists across route switches until page reload).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CustomStyleState {
    pub gender: Option<Gender>,
    pub age: Option<AgeGroup>,
    pub skin: Option<SkinTone>,
    pub body_fit: Option<BodyFit>,
    pub garment_pref: Option<GarmentPref>,
    pub completed: bool,
}

impl CustomStyleState {
    pub fn all_selected(&self) -> bool {
        self.gender.is_some()
            && self.age.is_some()
            && self.skin.is_some()
            && self.body_fit.is_some()
            && self.garment_pref.is_some()
    }
}

#[derive(Clone, Copy)]
struct ColorPairing {
    top_name: &'static str,
    top_hex: &'static str,
    bottom_name: &'static str,
    bottom_hex: &'static str,
    occasion: &'static str,
    note: &'static str,
}

fn recommend_pairings(skin: SkinTone, gender: Gender, age: AgeGroup) -> Vec<ColorPairing> {
    let mut list = match skin {
        SkinTone::Fair => vec![
            ColorPairing {
                top_name: "Slate Blue Oxford",
                top_hex: "#334763",
                bottom_name: "Charcoal Trousers",
                bottom_hex: "#2d3038",
                occasion: "Smart Day / Office",
                note: "Cool slate blue adds crisp contrast without washing out fair undertones.",
            },
            ColorPairing {
                top_name: "Burgundy Heavy Tee",
                top_hex: "#6e2736",
                bottom_name: "Obsidian Slim Jeans",
                bottom_hex: "#19191e",
                occasion: "Evening Casual",
                note: "Deep wine tones bring warmth and sharp definition against fair skin.",
            },
            ColorPairing {
                top_name: "Forest Sage Polo",
                top_hex: "#53685e",
                bottom_name: "Ecru / Cream Chinos",
                bottom_hex: "#e6dec8",
                occasion: "Weekend Resort",
                note: "Muted earth green balanced with warm cream trousers looks effortless.",
            },
        ],
        SkinTone::Wheatish => vec![
            ColorPairing {
                top_name: "Ivory Linen Shirt",
                top_hex: "#ebe2d2",
                bottom_name: "Raw Indigo Selvedge",
                bottom_hex: "#1d2538",
                occasion: "Signature Everyday",
                note: "Warm ivory illuminates wheatish complexions far better than stark white.",
            },
            ColorPairing {
                top_name: "Sage Knit Half-Shirt",
                top_hex: "#53685e",
                bottom_name: "Obsidian Slim Jeans",
                bottom_hex: "#19191e",
                occasion: "Smart Casual",
                note: "Earthy sage harmonizes naturally with warm-medium Indian skin tones.",
            },
            ColorPairing {
                top_name: "Terracotta Linen Shirt",
                top_hex: "#9b5642",
                bottom_name: "Charcoal Wool Trousers",
                bottom_hex: "#2e3138",
                occasion: "Dinner / Date",
                note: "Warm clay and rich charcoal add depth without overpowering.",
            },
        ],
        SkinTone::Dark => vec![
            ColorPairing {
                top_name: "Chalk / Cream Linen",
                top_hex: "#f2eadc",
                bottom_name: "Charcoal Pleated Trousers",
                bottom_hex: "#2c2f36",
                occasion: "Standout Contrast",
                note: "Luminous cream creates a striking, editorial contrast on dark skin tones.",
            },
            ColorPairing {
                top_name: "Gold / Ochre Knit",
                top_hex: "#d4a644",
                bottom_name: "Obsidian Slim Jeans",
                bottom_hex: "#16161a",
                occasion: "Statement Evening",
                note: "Warm metallic gold tones radiate against rich dark complexions.",
            },
            ColorPairing {
                top_name: "Sky Blue Poplin",
                top_hex: "#8ab2d6",
                bottom_name: "Raw Indigo Selvedge",
                bottom_hex: "#1e273d",
                occasion: "Smart Tailored",
                note: "Clean pastel blue lifts the upper frame with crisp contrast.",
            },
        ],
    };

    if age == AgeGroup::Child {
        list.truncate(2);
        list.push(ColorPairing {
            top_name: if gender == Gender::Female {
                "Soft Chalk Tee"
            } else {
                "Slate Blue Tee"
            },
            top_hex: if gender == Gender::Female {
                "#ece5d8"
            } else {
                "#334763"
            },
            bottom_name: "Indigo Comfort Jeans",
            bottom_hex: "#24304a",
            occasion: "Play & Outing",
            note: "Breathable cotton tops paired with durable dark denim stay neat all day.",
        });
    }
    list
}

fn score_product(p: &Product, age: AgeGroup, fit: BodyFit, pref: GarmentPref) -> i32 {
    let mut score = 0;
    if pref.matches(p.category) {
        score += 20;
    }
    match fit {
        BodyFit::Thin
            if matches!(
                p.category,
                Category::TShirts | Category::Trousers | Category::Jackets
            ) =>
        {
            score += 8;
        }
        BodyFit::Healthy
            if matches!(
                p.category,
                Category::FullShirts | Category::Jeans | Category::Knitwear
            ) =>
        {
            score += 8;
        }
        BodyFit::Plus
            if matches!(
                p.category,
                Category::HalfShirts | Category::Jackets | Category::Trousers
            ) =>
        {
            score += 8;
        }
        _ => {}
    }
    if age == AgeGroup::Child && matches!(p.category, Category::TShirts | Category::Knitwear) {
        score += 6;
    }
    score
}

/// Interactive personal styling & outfit color-matching page (`/custom`).
#[component]
pub fn Custom() -> Element {
    let mut style_state = use_context::<Signal<CustomStyleState>>();
    let mut modal_open = use_signal(|| !style_state().completed);
    let mut step = use_signal(|| 1usize);
    let mut auth_modal = use_context::<AuthModalSignal>();

    let st = style_state();
    let g = st.gender.unwrap_or(Gender::Male);
    let a = st.age.unwrap_or(AgeGroup::YoungAdult);
    let s = st.skin.unwrap_or(SkinTone::Wheatish);
    let f = st.body_fit.unwrap_or(BodyFit::Healthy);
    let gp = st.garment_pref.unwrap_or(GarmentPref::All);

    let pairings = recommend_pairings(s, g, a);
    let aud = a.audience(g);

    let mut curated: Vec<&Product> = CATALOG
        .iter()
        .filter(|p| p.matches_audience(aud))
        .filter(|p| gp == GarmentPref::All || gp.matches(p.category))
        .collect();

    if curated.is_empty() {
        curated = CATALOG.iter().filter(|p| p.matches_audience(aud)).collect();
    }
    curated.sort_by_key(|p| std::cmp::Reverse(score_product(p, a, f, gp)));

    let step_titles = ["Gender", "Age", "Skin", "Fit", "Clothes"];
    let step_done = [
        st.gender.is_some(),
        st.age.is_some(),
        st.skin.is_some(),
        st.body_fit.is_some(),
        st.garment_pref.is_some(),
    ];
    let locked = modal_open() || !st.completed;

    rsx! {
        main {
            class: if locked { "shop-page custom-page custom-locked-blur" } else { "shop-page custom-page" },
            aria_hidden: if locked { "true" } else { "false" },

            // Best Shirt & Pants/Jeans Color Combinations
            section { class: "custom-pairings-section",
                div { class: "ll-section-header", style: "margin-bottom: 14px;",
                    div {
                        h2 { class: "ll-section-title", style: "font-size: clamp(20px, 2.5vw, 26px);", "Best Color Combinations" }
                        p { class: "ll-section-sub", "Shirt & T-shirt to Jeans/Trousers pairings tuned for {s.label()} skin." }
                    }
                }
                div { class: "custom-pairings-grid",
                    for pair in pairings {
                        article { class: "custom-pairing-card",
                            div { class: "custom-pairing-swatches",
                                div { class: "custom-swatch-block",
                                    span { class: "custom-swatch-circle", style: "background: {pair.top_hex};" }
                                    div {
                                        span { class: "custom-swatch-role", "Top / Shirt" }
                                        strong { class: "custom-swatch-name", "{pair.top_name}" }
                                    }
                                }
                                span { class: "custom-plus", "+" }
                                div { class: "custom-swatch-block",
                                    span { class: "custom-swatch-circle", style: "background: {pair.bottom_hex};" }
                                    div {
                                        span { class: "custom-swatch-role", "Pants / Jeans" }
                                        strong { class: "custom-swatch-name", "{pair.bottom_name}" }
                                    }
                                }
                            }
                            div { class: "custom-pairing-meta",
                                span { class: "custom-occasion-tag", "{pair.occasion}" }
                                p { class: "custom-pairing-note", "{pair.note}" }
                            }
                        }
                    }
                }
            }

            // Curated Collection Matching Their Profile
            section { class: "custom-results-section",
                div { class: "ll-section-header", style: "margin-bottom: 16px;",
                    div {
                        h2 { class: "ll-section-title", style: "font-size: clamp(20px, 2.5vw, 26px);", "Curated For You" }
                        p { class: "ll-section-sub", "Top {curated.len()} pieces selected for your build, age, and skin tone." }
                    }
                }
                div { class: "prod-grid",
                    for (idx, product) in curated.into_iter().copied().enumerate() {
                        ProductCard {
                            key: "custom-{product.id}",
                            product,
                            index: idx,
                        }
                    }
                }
            }
        }

        // Mandatory Material 3 Container Box Dialog (strong privacy-grade blur, non-interactable bg, no X button)
        if locked {
            div {
                class: "cart-backdrop custom-dialog-overlay",
                onclick: move |e| e.stop_propagation(),
                div {
                    class: "md3-dialog-surface",
                    style: "max-width: 460px;",
                    role: "dialog",
                    aria_modal: "true",
                    aria_labelledby: "md3-custom-dialog-title",
                    onclick: move |e| e.stop_propagation(),

                    div { class: "md3-dialog-header", style: "margin-bottom: 12px;",
                        h3 { id: "md3-custom-dialog-title", class: "md3-dialog-title", "Custom Style Profile" }
                    }

                    nav { class: "custom-stepper", style: "margin-bottom: 16px;", aria_label: "Customization steps",
                        for (idx, title) in step_titles.into_iter().enumerate() {
                            {
                                let n = idx + 1;
                                let is_active = step() == n;
                                let is_done = step_done[idx];
                                let can_open = is_done || n == 1 || step_done[idx.saturating_sub(1)];
                                rsx! {
                                    button {
                                        r#type: "button",
                                        disabled: !can_open,
                                        class: if is_active { "custom-step-pill active" } else if is_done { "custom-step-pill done" } else { "custom-step-pill" },
                                        onclick: move |_| {
                                            if can_open {
                                                step.set(n);
                                            }
                                        },
                                        span { class: "custom-step-num", "{n}" }
                                        span { "{title}" }
                                    }
                                }
                            }
                        }
                    }

                    if step() == 1 {
                        div { class: "custom-step-body",
                            p { class: "md3-dialog-body", style: "margin-bottom: 14px;", "1. Select Gender" }
                            div { class: "custom-modal-list",
                                for opt in Gender::ALL {
                                    {
                                        let is_sel = st.gender == Some(opt);
                                        rsx! {
                                            button {
                                                r#type: "button",
                                                class: if is_sel { "md3-menu-item selected custom-modal-item" } else { "md3-menu-item custom-modal-item" },
                                                onclick: move |_| {
                                                    style_state.with_mut(|cs| cs.gender = Some(opt));
                                                    step.set(2);
                                                },
                                                span { "{opt.label()}" }
                                                if is_sel {
                                                    span { class: "custom-check", "✓" }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    } else if step() == 2 {
                        div { class: "custom-step-body",
                            p { class: "md3-dialog-body", style: "margin-bottom: 14px;", "2. Select Age ({g.label()})" }
                            div { class: "custom-modal-list",
                                for opt in AgeGroup::ALL {
                                    {
                                        let is_sel = st.age == Some(opt);
                                        rsx! {
                                            button {
                                                r#type: "button",
                                                class: if is_sel { "md3-menu-item selected custom-modal-item" } else { "md3-menu-item custom-modal-item" },
                                                onclick: move |_| {
                                                    style_state.with_mut(|cs| cs.age = Some(opt));
                                                    step.set(3);
                                                },
                                                span { "{opt.label(g)}" }
                                                if is_sel {
                                                    span { class: "custom-check", "✓" }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    } else if step() == 3 {
                        div { class: "custom-step-body",
                            p { class: "md3-dialog-body", style: "margin-bottom: 14px;", "3. Select Body Natural Color" }
                            div { class: "custom-modal-list",
                                for opt in SkinTone::ALL {
                                    {
                                        let is_sel = st.skin == Some(opt);
                                        rsx! {
                                            button {
                                                r#type: "button",
                                                class: if is_sel { "md3-menu-item selected custom-modal-item" } else { "md3-menu-item custom-modal-item" },
                                                onclick: move |_| {
                                                    style_state.with_mut(|cs| cs.skin = Some(opt));
                                                    step.set(4);
                                                },
                                                div { style: "display: flex; align-items: center; gap: 12px;",
                                                    span {
                                                        class: "custom-skin-swatch",
                                                        style: "width: 24px; height: 24px; background: {opt.swatch()};",
                                                    }
                                                    span { "{opt.label()}" }
                                                }
                                                if is_sel {
                                                    span { class: "custom-check", "✓" }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    } else if step() == 4 {
                        div { class: "custom-step-body",
                            p { class: "md3-dialog-body", style: "margin-bottom: 14px;", "4. Select Body Fitness" }
                            div { class: "custom-modal-list",
                                for opt in BodyFit::ALL {
                                    {
                                        let is_sel = st.body_fit == Some(opt);
                                        rsx! {
                                            button {
                                                r#type: "button",
                                                class: if is_sel { "md3-menu-item selected custom-modal-item" } else { "md3-menu-item custom-modal-item" },
                                                onclick: move |_| {
                                                    style_state.with_mut(|cs| cs.body_fit = Some(opt));
                                                    step.set(5);
                                                },
                                                span { "{opt.label()}" }
                                                if is_sel {
                                                    span { class: "custom-check", "✓" }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    } else {
                        div { class: "custom-step-body",
                            p { class: "md3-dialog-body", style: "margin-bottom: 14px;", "5. Select Clothes" }
                            div { class: "custom-modal-list",
                                for opt in GarmentPref::ALL {
                                    {
                                        let is_sel = st.garment_pref == Some(opt);
                                        rsx! {
                                            button {
                                                r#type: "button",
                                                class: if is_sel { "md3-menu-item selected custom-modal-item" } else { "md3-menu-item custom-modal-item" },
                                                onclick: move |_| {
                                                    style_state.with_mut(|cs| {
                                                        cs.garment_pref = Some(opt);
                                                        if cs.all_selected() {
                                                            cs.completed = true;
                                                            modal_open.set(false);
                                                        }
                                                    });
                                                },
                                                span { "{opt.label()}" }
                                                if is_sel {
                                                    span { class: "custom-check", "✓" }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }

                    if step() > 1 {
                        div { class: "md3-dialog-actions", style: "margin-top: 18px;",
                            button {
                                r#type: "button",
                                class: "md3-text-btn",
                                onclick: move |_| step.set(step() - 1),
                                "Back"
                            }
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

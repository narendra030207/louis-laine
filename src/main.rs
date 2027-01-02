mod components;

use dioxus::prelude::*;

use components::account::Account;
use components::auth_prompt::{AuthModalSignal, AuthPrompt, AuthUser, AuthUserSignal};
use components::cart_drawer::CartDrawer;
use components::category::{CategoryFilter, CategoryPage};
use components::checkout::Checkout;
use components::contacts::Contact;
use components::custom::{Custom, CustomStyleState};
use components::home::Home;
use components::privacy_policy::PrivacyPolicy;
use components::product_detail::ProductDetail;
use components::region_modal::RegionModal;
use components::state::{find_country, StoreState};
use components::terms::Terms;
use components::trends::Trends;
use components::wishlist::Wishlist;

#[derive(Debug, Clone, Routable, PartialEq)]
#[rustfmt::skip]
pub enum Route {
    #[layout(Navbar)]
    #[route("/")]
    Home {},
    #[route("/category")]
    CategoryPage {},
    #[route("/category/:category")]
    CategoryFilter { category: String },
    #[route("/custom")]
    Custom {},
    #[route("/trends")]
    Trends {},
    #[route("/product/:id")]
    ProductDetail { id: usize },
    #[route("/wishlist")]
    Wishlist {},
    #[route("/checkout")]
    Checkout {},
    #[route("/privacy-policy")]
    PrivacyPolicy {},
    #[route("/terms-and-conditions")]
    Terms {},
    #[route("/contacts")]
    Contact {},
    #[route("/account")]
    Account {},
    #[route("/:..segments")]
    PageNotFound { segments: Vec<String> },
}

const MAIN_CSS: Asset = asset!("/assets/main.css");
const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let mut store = use_signal(StoreState::default);
    let custom_style = use_signal(CustomStyleState::default);
    let mut auth_modal = use_signal(|| false);
    let mut auth_user = use_signal(|| None::<AuthUser>);
    use_context_provider(|| store);
    use_context_provider(|| custom_style);
    use_context_provider(|| AuthModalSignal(auth_modal));
    use_context_provider(|| AuthUserSignal(auth_user));

    // Auto-clear toast messages after 2.6 seconds
    use_effect(move || {
        if store().toast.is_some() {
            spawn(async move {
                let _ = document::eval("await new Promise(r => setTimeout(r, 2600));").await;
                store.with_mut(|s| s.toast = None);
            });
        }
    });

    // Fetch real-time live INR exchange rates so USD/GBP/EUR/etc. stay accurate in real time
    use_effect(move || {
        spawn(async move {
            let js = r#"
                try {
                    const res = await fetch('https://open.er-api.com/v6/latest/INR', { cache: 'no-store' });
                    if (!res.ok) return '';
                    const data = await res.json();
                    const r = data && data.rates;
                    if (!r || !r.USD) return '';
                    return [r.USD, r.GBP, r.EUR, r.CAD, r.AUD, r.AED, r.JPY].join('\n');
                } catch(_) {
                    return '';
                }
            "#;
            if let Ok(val) = document::eval(js).await {
                if let Some(raw) = val.as_str() {
                    if !raw.is_empty() {
                        let nums: Vec<f64> = raw
                            .split('\n')
                            .filter_map(|p| p.trim().parse::<f64>().ok())
                            .collect();
                        if nums.len() == 7 {
                            store.with_mut(|s| {
                                s.rates.usd = nums[0];
                                s.rates.gbp = nums[1];
                                s.rates.eur = nums[2];
                                s.rates.cad = nums[3];
                                s.rates.aud = nums[4];
                                s.rates.aed = nums[5];
                                s.rates.jpy = nums[6];
                                s.rates.is_live = true;
                            });
                        }
                    }
                }
            }
        });
    });

    // Restore saved currency (INR/USD) & shipping country, or auto-detect via IP (India -> ₹ INR, worldwide -> $ USD)
    use_effect(move || {
        spawn(async move {
            let js = r#"
                let savedCur = '';
                let savedCode = '';
                let savedSt = '';
                try {
                    savedCur = (localStorage.getItem('louis_currency') || '').toUpperCase();
                    savedCode = (localStorage.getItem('louis_country') || '').toUpperCase();
                    savedSt = localStorage.getItem('louis_state') || '';
                } catch(_) {}

                let detected = '';
                const isNativeAndroid = typeof window.LouisAndroidBridge !== 'undefined';
                if (!isNativeAndroid) {
                    try {
                        const h = (window.location.hostname || '').toLowerCase();
                        const isLocal = (typeof window.__louisIsLoopbackHost === 'function')
                            ? window.__louisIsLoopbackHost(h)
                            : (h === 'localhost' || h === '127.0.0.1' || h === '::1' || h === '[::1]' || h === '0.0.0.0' || h.endsWith('.localhost'));
                        if (isLocal) detected = 'IN';
                    } catch(_) {}
                }

                if (!detected) {
                    try {
                        const cachedIp = (sessionStorage.getItem('louis_ip_country') || '').toUpperCase();
                        if (/^[A-Z]{2}$/.test(cachedIp)) detected = cachedIp;
                    } catch(_) {}
                }

                if (!detected) {
                    const fetchCode = async (url) => {
                        try {
                            const res = await fetch(url, { cache: 'no-store' });
                            if (!res.ok) return '';
                            const txt = (await res.text()).trim().toUpperCase();
                            return /^[A-Z]{2}$/.test(txt) ? txt : '';
                        } catch(_) {
                            return '';
                        }
                    };
                    detected = await fetchCode('https://ipapi.co/country/');
                    if (!detected) detected = await fetchCode('https://get.geojs.io/v1/ip/country.txt');
                    if (detected) {
                        try { sessionStorage.setItem('louis_ip_country', detected); } catch(_) {}
                    }
                }

                const country = savedCode || detected || 'US';
                const currency = (savedCur === 'INR' || savedCur === 'USD')
                    ? savedCur
                    : (detected === 'IN' ? 'INR' : 'USD');

                return currency + '\n' + country + '\n' + savedSt;
            "#;
            if let Ok(val) = document::eval(js).await {
                if let Some(raw) = val.as_str() {
                    if !raw.is_empty() {
                        let mut parts = raw.splitn(3, '\n');
                        let currency = parts.next().unwrap_or("USD");
                        let code = parts.next().unwrap_or("US");
                        let st_saved = parts.next().unwrap_or("");
                        let c = find_country(code);
                        let st_final = if st_saved.is_empty() {
                            c.states.first().copied().unwrap_or("").to_string()
                        } else {
                            st_saved.to_string()
                        };
                        store.with_mut(|s| {
                            s.currency_code =
                                if currency == "INR" { "INR" } else { "USD" }.to_string();
                            s.country_code = c.code.to_string();
                            s.state_name = st_final;
                        });
                    }
                }
            }
        });
    });

    // If opened with ?mobile_auth=1 (preserved in sessionStorage before router cleans URL) and not signed in yet, open the login prompt automatically
    use_effect(move || {
        spawn(async move {
            let js = "return (new URLSearchParams(window.location.search).get('mobile_auth') === '1' || sessionStorage.getItem('louis_mobile_auth') === '1') && !(localStorage.getItem('louis_user_email') || '');";
            if let Ok(val) = document::eval(js).await {
                if val.as_bool() == Some(true) {
                    auth_modal.set(true);
                }
            }
        });
    });

    // Restore saved session, listen for live Google/Supabase auth events & dismiss preloader
    use_effect(move || {
        spawn(async move {
            let js = r#"
                const restoreFromNative = () => {
                    try {
                        if (!(localStorage.getItem('louis_user_email') || '') &&
                            window.LouisAndroidBridge &&
                            typeof window.LouisAndroidBridge.getSavedSession === 'function') {
                            const raw = window.LouisAndroidBridge.getSavedSession();
                            if (raw) {
                                const u = JSON.parse(raw);
                                if (u && u.email) {
                                    localStorage.setItem('louis_user_email', u.email);
                                    localStorage.setItem('louis_user_name', u.name || u.email.split('@')[0]);
                                    localStorage.setItem('louis_user_provider', u.provider || 'google');
                                    if (u.picture) {
                                        localStorage.setItem('louis_user_picture', u.picture);
                                    } else {
                                        localStorage.removeItem('louis_user_picture');
                                    }
                                }
                            }
                        }
                    } catch(_) {}
                };
                const sendCurrent = () => {
                    restoreFromNative();
                    try {
                        const email = localStorage.getItem('louis_user_email') || '';
                        const name = localStorage.getItem('louis_user_name') || '';
                        const provider = localStorage.getItem('louis_user_provider') || 'email';
                        const picture = localStorage.getItem('louis_user_picture') || '';
                        if (email) {
                            dioxus.send('user\n' + email + '\n' + (name || email.split('@')[0]) + '\n' + provider + '\n' + picture);
                            return;
                        }
                    } catch(_) {}
                    dioxus.send('none');
                };
                sendCurrent();
                window.addEventListener('louis-auth-changed', sendCurrent);
            "#;
            let mut eval = document::eval(js);
            while let Ok(s) = eval.recv::<String>().await {
                if s == "none" {
                    auth_user.set(None);
                } else if let Some(rest) = s.strip_prefix("user\n") {
                    let mut parts = rest.splitn(4, '\n');
                    let email = parts.next().unwrap_or("").to_string();
                    let name = parts.next().unwrap_or("").to_string();
                    let provider = parts.next().unwrap_or("email").to_string();
                    let picture = parts
                        .next()
                        .filter(|p| !p.is_empty())
                        .map(|p| p.to_string());
                    if !email.is_empty() {
                        auth_user.set(Some(AuthUser {
                            name,
                            email,
                            provider,
                            picture,
                        }));
                    }
                }
            }
        });
        let _ = document::eval(
            r#"
            (function waitForStylesAndReveal() {
                if (window.__louisRevealStarted) return;
                window.__louisRevealStarted = true;
                const minDelay = new Promise((r) => setTimeout(r, 260));
                const stylesReady = new Promise((resolve) => {
                    let attempts = 0;
                    const check = () => {
                        attempts += 1;
                        const links = Array.from(document.querySelectorAll('link[rel="stylesheet"]'));
                        const allLoaded = links.length >= 2 && links.every((l) => {
                            try { return !!l.sheet && l.sheet.cssRules.length > 0; } catch(_) { return !!l.sheet; }
                        });
                        if (allLoaded || attempts > 120) {
                            resolve();
                            return;
                        }
                        requestAnimationFrame(check);
                    };
                    requestAnimationFrame(check);
                    setTimeout(resolve, 4500);
                });
                Promise.all([minDelay, stylesReady]).then(() => {
                    requestAnimationFrame(() => {
                        requestAnimationFrame(() => {
                            window.__louisStylesReady = true;
                            document.body.classList.add('app-loaded');
                            setTimeout(() => {
                                const loader = document.getElementById('preloader');
                                if (loader) loader.remove();
                                const mobileLoader = document.getElementById('ll-mobile-splash');
                                if (mobileLoader) mobileLoader.remove();
                            }, 320);
                        });
                    });
                });
            })();
            "#,
        );
    });

    rsx! {
        document::Title { "LOUIS LAINE — Ready-to-Wear Fashion" }
        document::Link { rel: "icon", r#type: "image/svg+xml", href: "/favicon.svg?v=3" }
        // Critical anti-FOUC inline CSS so mobile WebView never flashes unstyled HTML
        document::Style {
            r#"
            html, body {{ margin: 0; padding: 0; background: #070709; }}
            @media (prefers-color-scheme: light) {{ html, body {{ background: #f4efe6; }} }}
            .app-shell {{ opacity: 0; visibility: hidden; transition: opacity 0.25s ease; }}
            body.app-loaded .app-shell {{ opacity: 1; visibility: visible; }}
            #ll-mobile-splash {{
                position: fixed; inset: 0; z-index: 9998;
                display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 20px;
                background: radial-gradient(circle at 50% 42%, #18131d 0%, #080709 68%);
                transition: opacity 0.35s ease, visibility 0.35s ease;
            }}
            .ll-mobile-progress {{
                width: 168px; height: 3px; border-radius: 4px; overflow: hidden; position: relative;
                background: rgba(212, 175, 106, 0.18);
            }}
            .ll-mobile-progress::before {{
                content: ''; position: absolute; inset: 0; border-radius: 4px; width: 100%;
                background: linear-gradient(90deg, #b58c48, #f3da9f, #d4af6a);
                animation: llMobileIndeterminate 1.45s cubic-bezier(0.65, 0, 0.35, 1) infinite;
                transform-origin: 0% 50%;
            }}
            @keyframes llMobileIndeterminate {{
                0% {{ transform: translateX(-100%) scaleX(0.2); }}
                50% {{ transform: translateX(0) scaleX(0.5); }}
                100% {{ transform: translateX(100%) scaleX(0.2); }}
            }}
            @media (prefers-color-scheme: light) {{
                #ll-mobile-splash {{ background: radial-gradient(circle at 50% 42%, #ffffff 0%, #f1ece2 72%); }}
                .ll-mobile-progress {{ background: rgba(166, 124, 46, 0.2); }}
            }}
            body.app-loaded #ll-mobile-splash {{ opacity: 0; visibility: hidden; pointer-events: none; }}
            "#
        }
        document::Stylesheet { rel: "stylesheet", href: MAIN_CSS }
        document::Stylesheet { rel: "stylesheet", href: TAILWIND_CSS }
        div { id: "ll-mobile-splash", aria_label: "Loading LOUIS LAINE",
            svg {
                width: "68",
                height: "68",
                view_box: "0 0 100 100",
                fill: "none",
                defs {
                    linearGradient {
                        id: "mobile-ll-gold",
                        x1: "0%",
                        y1: "0%",
                        x2: "100%",
                        y2: "100%",
                        stop { offset: "0%", stop_color: "#f5de8e" }
                        stop { offset: "28%", stop_color: "#d4a644" }
                        stop { offset: "55%", stop_color: "#f9e9a8" }
                        stop { offset: "80%", stop_color: "#c99635" }
                        stop { offset: "100%", stop_color: "#e8c462" }
                    }
                }
                path {
                    d: "M 14.83 12.0 L 22.12 12.0 Q 20.91 12.54 20.91 13.89 L 20.91 60.33 L 68.97 60.33 Q 70.32 60.33 70.86 59.11 L 70.86 66.4 Q 70.32 65.19 68.97 65.19 L 16.05 65.19 L 16.05 13.89 Q 16.05 12.54 14.83 12.0 Z M 34.54 33.46 L 41.83 33.46 Q 40.62 34.0 40.62 35.35 L 40.62 81.93 L 83.28 81.93 Q 84.63 81.93 85.17 80.71 L 85.17 88.0 Q 84.63 86.79 83.28 86.79 L 35.76 86.79 L 35.76 35.35 Q 35.76 34.0 34.54 33.46 Z",
                    fill: "url(#mobile-ll-gold)",
                }
            }
            div { class: "ll-mobile-progress" }
        }
        div { class: "app-shell",
            Router::<Route> {}
        }
    }
}

#[component]
fn Navbar() -> Element {
    let current_route = use_route::<Route>();
    let mut store = use_context::<Signal<StoreState>>();
    let nav = use_navigator();
    let mut is_offline = use_signal(|| false);

    // Monitor live online/offline status
    use_effect(move || {
        spawn(async move {
            let js = r#"
                (async () => {
                    const sendNet = () => {
                        dioxus.send(navigator.onLine ? "net:online" : "net:offline");
                    };
                    sendNet();
                    window.addEventListener('online', sendNet);
                    window.addEventListener('offline', sendNet);
                })();
            "#;
            let mut eval = document::eval(js);
            while let Ok(msg) = eval.recv::<String>().await {
                match msg.as_str() {
                    "net:offline" => is_offline.set(true),
                    "net:online" => is_offline.set(false),
                    _ => {}
                }
            }
        });
    });

    let is_home = current_route == Route::Home {};
    let is_wish = current_route == Route::Wishlist {};
    let is_custom = current_route == Route::Custom {};
    let is_trends = current_route == Route::Trends {};
    let is_account = current_route == Route::Account {};
    let is_category_active = matches!(
        current_route,
        Route::CategoryPage {} | Route::CategoryFilter { .. } | Route::ProductDetail { .. }
    );
    let is_legal_page = matches!(current_route, Route::PrivacyPolicy {} | Route::Terms {});

    // Sync Dioxus Router (MemoryHistory on mobile WebView) with Android Back button
    // and reset scroll position smoothly when navigating between routes.
    let mut prev_route = use_signal(|| current_route.clone());
    if *prev_route.peek() != current_route {
        prev_route.set(current_route.clone());
        let can_go_back_now = nav.can_go_back();
        let _ = document::eval(&format!(
            "window.__louisCanGoBack = {}; window.scrollTo({{ top: 0, behavior: 'auto' }});",
            if can_go_back_now { "true" } else { "false" }
        ));
    } else {
        let can_go_back_now = nav.can_go_back();
        let _ = document::eval(&format!(
            "window.__louisCanGoBack = {};",
            if can_go_back_now { "true" } else { "false" }
        ));
    }
    use_effect(move || {
        spawn(async move {
            let mut eval = document::eval(
                "window.addEventListener('louis-android-back', () => dioxus.send('back'));",
            );
            while let Ok(msg) = eval.recv::<String>().await {
                if msg == "back" && nav.can_go_back() {
                    nav.go_back();
                }
            }
        });
    });
    let bag_count = store().cart_count();
    let wish_count = store().wishlist.len();
    let currency_sym = store().currency_symbol();

    rsx! {
        header { class: "ll-nav",
            div { class: "ll-brand", style: "cursor: default;",
                div { class: "ll-brand-mark",
                    svg {
                        view_box: "0 0 100 100",
                        width: "22",
                        height: "22",
                        fill: "none",
                        defs {
                            linearGradient {
                                id: "nav-ll-gold",
                                x1: "0%",
                                y1: "0%",
                                x2: "100%",
                                y2: "100%",
                                stop { offset: "0%", stop_color: "#f5de8e" }
                                stop { offset: "35%", stop_color: "#d4a644" }
                                stop { offset: "65%", stop_color: "#f9e9a8" }
                                stop { offset: "100%", stop_color: "#c99635" }
                            }
                        }
                        path {
                            d: "M 14.83 12.0 L 22.12 12.0 Q 20.91 12.54 20.91 13.89 L 20.91 60.33 L 68.97 60.33 Q 70.32 60.33 70.86 59.11 L 70.86 66.4 Q 70.32 65.19 68.97 65.19 L 16.05 65.19 L 16.05 13.89 Q 16.05 12.54 14.83 12.0 Z M 34.54 33.46 L 41.83 33.46 Q 40.62 34.0 40.62 35.35 L 40.62 81.93 L 83.28 81.93 Q 84.63 81.93 85.17 80.71 L 85.17 88.0 Q 84.63 86.79 83.28 86.79 L 35.76 86.79 L 35.76 35.35 Q 35.76 34.0 34.54 33.46 Z",
                            fill: "url(#nav-ll-gold)",
                        }
                    }
                }
                div { class: "ll-brand-text",
                    span { class: "ll-brand-name", "LOUIS LAINE" }
                    span { class: "ll-brand-sub", "Ready-to-Wear" }
                }
            }

            if !is_legal_page {
                nav { class: "ll-nav-links ll-desktop-links",
                    Link {
                        to: Route::Home {},
                        class: if is_home { "ll-nav-link active" } else { "ll-nav-link" },
                        "Home"
                    }
                    Link {
                        to: Route::CategoryPage {},
                        class: if is_category_active { "ll-nav-link active" } else { "ll-nav-link" },
                        "Category"
                    }
                    Link {
                        to: Route::Custom {},
                        class: if is_custom { "ll-nav-link active" } else { "ll-nav-link" },
                        "Custom"
                    }
                    Link {
                        to: Route::Trends {},
                        class: if is_trends { "ll-nav-link active" } else { "ll-nav-link" },
                        "Trends"
                    }
                    Link {
                        to: Route::Account {},
                        class: if is_account { "ll-nav-link active" } else { "ll-nav-link" },
                        "Account"
                    }
                }
            }

            div { class: "ll-nav-actions",
                // Currency Circular Icon Button (₹ INR in India / $ USD worldwide)
                button {
                    r#type: "button",
                    class: "pwa-icon-btn",
                    title: "Select Currency",
                    aria_label: "Select Currency",
                    style: "font-family: var(--font-sans); font-size: 15px; font-weight: 600; line-height: 1; padding: 0;",
                    onclick: move |_| store.with_mut(|s| s.region_modal_open = true),
                    "{currency_sym}"
                }

                // Shopping Bag Icon Button with Live Count Badge
                button {
                    r#type: "button",
                    class: "pwa-icon-btn nav-bag-btn",
                    title: "Shopping Bag",
                    aria_label: "Shopping Bag",
                    onclick: move |_| store.with_mut(|s| s.cart_open = true),
                    svg {
                        width: "18",
                        height: "18",
                        view_box: "0 0 24 24",
                        fill: "none",
                        stroke: "currentColor",
                        stroke_width: "1.9",
                        stroke_linecap: "round",
                        stroke_linejoin: "round",
                        path { d: "M6 2L3 6v14a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2V6l-3-4z" }
                        line { x1: "3", y1: "6", x2: "21", y2: "6" }
                        path { d: "M16 10a4 4 0 0 1-8 0" }
                    }
                    if bag_count > 0 {
                        span { class: "nav-bag-badge", "{bag_count}" }
                    }
                }

                // Wishlist Circular Icon Button (moved from bottom navbar; replaces Login icon)
                Link {
                    to: Route::Wishlist {},
                    class: "pwa-icon-btn nav-bag-btn",
                    title: "Wishlist",
                    aria_label: "Wishlist",
                    style: if is_wish { "color: var(--gold-bright); border-color: var(--gold);" } else { "" },
                    svg {
                        width: "18",
                        height: "18",
                        view_box: "0 0 24 24",
                        fill: if is_wish { "currentColor" } else { "none" },
                        stroke: "currentColor",
                        stroke_width: "1.9",
                        stroke_linecap: "round",
                        stroke_linejoin: "round",
                        path { d: "M20.84 4.61a5.5 5.5 0 0 0-7.78 0L12 5.67l-1.06-1.06a5.5 5.5 0 0 0-7.78 7.78l1.06 1.06L12 21.23l7.78-7.78 1.06-1.06a5.5 5.5 0 0 0 0-7.78z" }
                    }
                    if wish_count > 0 {
                        span { class: "nav-bag-badge", "{wish_count}" }
                    }
                }

            }
        }

        if is_offline() {
            div { class: "ll-offline-banner",
                span { style: "width: 8px; height: 8px; border-radius: 50%; background: #f43f5e; box-shadow: 0 0 10px rgba(244,63,94,0.85);" }
                span { "Offline — Reconnecting when signal returns" }
                a {
                    href: "/offline.html",
                    style: "color: var(--gold-bright); text-decoration: none; font-weight: 600; margin-left: 6px;",
                    "Status →"
                }
            }
        }

        if let Some(msg) = store().toast {
            div { class: "ll-toast", "{msg}" }
        }

        CartDrawer {}
        RegionModal {}
        AuthPrompt {}

        Outlet::<Route> {}

        // Modern fixed bottom navigation bar for mobile & tablet (hidden on desktop & legal pages)
        if !is_legal_page {
            nav { class: "ll-bottom-nav", aria_label: "Primary navigation",
                Link {
                    to: Route::Home {},
                    class: if is_home { "ll-bottom-item active" } else { "ll-bottom-item" },
                    svg {
                        width: "21",
                        height: "21",
                        view_box: "0 0 24 24",
                        fill: if is_home { "currentColor" } else { "none" },
                        stroke: "currentColor",
                        stroke_width: "1.9",
                        stroke_linecap: "round",
                        stroke_linejoin: "round",
                        path { d: "M3 9.5L12 3l9 6.5V20a1 1 0 0 1-1 1h-5.5v-6.5h-5V21H4a1 1 0 0 1-1-1V9.5z" }
                    }
                    span { class: "ll-bottom-label", "Home" }
                }
                Link {
                    to: Route::CategoryPage {},
                    class: if is_category_active { "ll-bottom-item active" } else { "ll-bottom-item" },
                    svg {
                        width: "21",
                        height: "21",
                        view_box: "0 0 24 24",
                        fill: if is_category_active { "currentColor" } else { "none" },
                        stroke: "currentColor",
                        stroke_width: "1.9",
                        stroke_linecap: "round",
                        stroke_linejoin: "round",
                        rect { x: "3", y: "3", width: "7", height: "7", rx: "1.5" }
                        rect { x: "14", y: "3", width: "7", height: "7", rx: "1.5" }
                        rect { x: "3", y: "14", width: "7", height: "7", rx: "1.5" }
                        rect { x: "14", y: "14", width: "7", height: "7", rx: "1.5" }
                    }
                    span { class: "ll-bottom-label", "Category" }
                }
                Link {
                    to: Route::Custom {},
                    class: if is_custom { "ll-bottom-item active" } else { "ll-bottom-item" },
                    svg {
                        width: "21",
                        height: "21",
                        view_box: "0 0 24 24",
                        fill: if is_custom { "currentColor" } else { "none" },
                        stroke: "currentColor",
                        stroke_width: "1.9",
                        stroke_linecap: "round",
                        stroke_linejoin: "round",
                        path { d: "M12 3l2.2 5.8L20 11l-5.8 2.2L12 19l-2.2-5.8L4 11l5.8-2.2L12 3z" }
                    }
                    span { class: "ll-bottom-label", "Custom" }
                }
                Link {
                    to: Route::Trends {},
                    class: if is_trends { "ll-bottom-item active" } else { "ll-bottom-item" },
                    svg {
                        width: "21",
                        height: "21",
                        view_box: "0 0 24 24",
                        fill: if is_trends { "currentColor" } else { "none" },
                        stroke: "currentColor",
                        stroke_width: "1.9",
                        stroke_linecap: "round",
                        stroke_linejoin: "round",
                        path { d: "M12 2c.6 3.2-1.2 5.1-2.7 6.8C8 10.3 7 11.7 7 14a5 5 0 0 0 10 0c0-3.3-2.2-5.6-3.4-7.4-.5-.8-.9-1.9-1.6-4.6z" }
                    }
                    span { class: "ll-bottom-label", "Trends" }
                }
                Link {
                    to: Route::Account {},
                    class: if is_account { "ll-bottom-item active" } else { "ll-bottom-item" },
                    svg {
                        width: "21",
                        height: "21",
                        view_box: "0 0 24 24",
                        fill: if is_account { "currentColor" } else { "none" },
                        stroke: "currentColor",
                        stroke_width: "1.9",
                        stroke_linecap: "round",
                        stroke_linejoin: "round",
                        path { d: "M20 21v-2a4 4 0 0 0-4-4H8a4 4 0 0 0-4 4v2" }
                        circle { cx: "12", cy: "7", r: "4" }
                    }
                    span { class: "ll-bottom-label", "Account" }
                }
            }
        }
    }
}

/// Handles legacy route aliases (`/shop`, `/profile`, `/contact`, `/login`) and unknown 404 paths.
#[component]
fn PageNotFound(segments: Vec<String>) -> Element {
    let nav = use_navigator();
    let mut auth_modal = use_context::<AuthModalSignal>();
    let first = segments
        .first()
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();
    let second = segments.get(1).cloned();
    let is_legacy = matches!(
        first.as_str(),
        "shop"
            | "products"
            | "catalog"
            | "profile"
            | "user"
            | "contact"
            | "login"
            | "signin"
            | "signup"
    );

    use_effect(move || {
        let f = first.clone();
        let s = second.clone();
        match f.as_str() {
            "shop" | "products" | "catalog" => {
                if let Some(cat) = s.filter(|v| !v.is_empty()) {
                    nav.replace(Route::CategoryFilter { category: cat });
                } else {
                    nav.replace(Route::CategoryPage {});
                }
            }
            "profile" | "user" => {
                nav.replace(Route::Account {});
            }
            "contact" => {
                nav.replace(Route::Contact {});
            }
            "login" | "signin" | "signup" => {
                auth_modal.0.set(true);
                nav.replace(Route::Home {});
            }
            _ => {}
        }
    });

    if is_legacy {
        return rsx! {
            main { class: "login-page" }
        };
    }

    rsx! {
        main { class: "login-page",
            div { class: "auth-popup-card login-page-card", style: "max-width: 480px; text-align: center; padding: 40px 28px;",
                div { class: "section-eyebrow", "404 — Page Not Found" }
                h1 { class: "legal-title", style: "font-size: 32px; margin: 10px 0 8px;", "Route Unavailable" }
                p { class: "auth-subtitle", style: "margin-bottom: 22px;",
                    "The page you requested does not exist. Return to LOUIS LAINE or explore our readymade collections."
                }
                div { style: "display: flex; flex-direction: column; gap: 10px;",
                    Link { to: Route::Home {}, class: "btn-gold", style: "width: 100%;", "Back to Home" }
                    Link { to: Route::CategoryPage {}, class: "btn-ghost", style: "width: 100%;", "Browse Categories" }
                }
            }
        }
    }
}

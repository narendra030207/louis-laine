mod components;

use dioxus::prelude::*;

use components::auth_prompt::{AuthModalSignal, AuthPrompt, AuthUser, AuthUserSignal};
use components::cart_drawer::CartDrawer;
use components::checkout::Checkout;
use components::home::Home;
use components::login::Login;
use components::privacy_policy::PrivacyPolicy;
use components::product_detail::ProductDetail;
use components::region_modal::RegionModal;
use components::shop::{Shop, ShopCategory};
use components::state::{find_country, StoreState};
use components::terms::Terms;
use components::wishlist::Wishlist;

#[derive(Debug, Clone, Routable, PartialEq)]
#[rustfmt::skip]
pub enum Route {
    #[layout(Navbar)]
    #[route("/")]
    Home {},
    #[route("/shop")]
    Shop {},
    #[route("/shop/:category")]
    ShopCategory { category: String },
    #[route("/product/:id")]
    ProductDetail { id: usize },
    #[route("/wishlist")]
    Wishlist {},
    #[route("/checkout")]
    Checkout {},
    #[route("/login")]
    Login {},
    #[route("/privacy-policy")]
    PrivacyPolicy {},
    #[route("/terms-and-conditions")]
    Terms {},
}

const MAIN_CSS: Asset = asset!("/assets/main.css");
const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let mut store = use_signal(StoreState::default);
    let auth_modal = use_signal(|| false);
    let mut auth_user = use_signal(|| None::<AuthUser>);
    use_context_provider(|| store);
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

    // Restore saved country & state currency preference from localStorage
    use_effect(move || {
        spawn(async move {
            let js = r#"
                try {
                    const code = localStorage.getItem('louis_country') || '';
                    const st = localStorage.getItem('louis_state') || '';
                    if (code) return code + '\n' + st;
                } catch(_) {}
                return '';
            "#;
            if let Ok(val) = document::eval(js).await {
                if let Some(raw) = val.as_str() {
                    if !raw.is_empty() {
                        let mut parts = raw.splitn(2, '\n');
                        let code = parts.next().unwrap_or("US");
                        let st_saved = parts.next().unwrap_or("");
                        let c = find_country(code);
                        let st_final = if st_saved.is_empty() {
                            c.states.first().copied().unwrap_or("").to_string()
                        } else {
                            st_saved.to_string()
                        };
                        store.with_mut(|s| {
                            s.country_code = c.code.to_string();
                            s.state_name = st_final;
                        });
                    }
                }
            }
        });
    });

    // Restore saved session, listen for live Google/Supabase auth events & dismiss preloader
    use_effect(move || {
        spawn(async move {
            let js = r#"
                const sendCurrent = () => {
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
            setTimeout(() => {
                document.body.classList.add('app-loaded');
                setTimeout(() => {
                    const loader = document.getElementById('preloader');
                    if (loader) loader.remove();
                }, 480);
            }, 420);
            "#,
        );
    });

    rsx! {
        document::Title { "LOUIS LAINE — Ready-to-Wear Fashion" }
        document::Link { rel: "icon", r#type: "image/svg+xml", href: "/favicon.svg?v=3" }
        document::Stylesheet { rel: "stylesheet", href: MAIN_CSS }
        document::Stylesheet { rel: "stylesheet", href: TAILWIND_CSS }
        div { class: "app-shell",
            Router::<Route> {}
        }
    }
}

#[component]
fn Navbar() -> Element {
    let current_route = use_route::<Route>();
    let mut store = use_context::<Signal<StoreState>>();
    let mut auth_modal = use_context::<AuthModalSignal>();
    let auth_user = use_context::<AuthUserSignal>();
    let nav = use_navigator();
    let mut is_installed = use_signal(|| false);
    let mut is_offline = use_signal(|| false);
    let mut pwa_guide_modal = use_signal(|| None::<String>);

    // Detect if LOUIS LAINE PWA is installed & monitor live online/offline status
    use_effect(move || {
        spawn(async move {
            let js = r#"
                (async () => {
                    try {
                        let installed = (typeof window.__louisDetectInstalledPWA === 'function')
                            ? await window.__louisDetectInstalledPWA()
                            : (typeof window.isPWAInstalled === 'function' ? window.isPWAInstalled() : false);
                        dioxus.send(installed ? "pwa:installed" : "pwa:not_installed");
                    } catch(_) {
                        dioxus.send("pwa:not_installed");
                    }
                    const sendNet = () => {
                        dioxus.send(navigator.onLine ? "net:online" : "net:offline");
                    };
                    sendNet();

                    window.addEventListener('pwa-install-state-changed', (e) => {
                        dioxus.send(Boolean(e && e.detail && e.detail.installed) ? "pwa:installed" : "pwa:not_installed");
                    });
                    window.addEventListener('appinstalled', () => dioxus.send("pwa:installed"));
                    window.addEventListener('beforeinstallprompt', () => dioxus.send("pwa:not_installed"));
                    window.addEventListener('online', sendNet);
                    window.addEventListener('offline', sendNet);
                })();
            "#;
            let mut eval = document::eval(js);
            while let Ok(msg) = eval.recv::<String>().await {
                match msg.as_str() {
                    "pwa:installed" => is_installed.set(true),
                    "pwa:not_installed" => is_installed.set(false),
                    "net:offline" => is_offline.set(true),
                    "net:online" => is_offline.set(false),
                    _ => {}
                }
            }
        });
    });

    // Trigger deferredInstallPrompt synchronously inside native DOM gesture
    use_effect(move || {
        let _ = document::eval(
            r#"
            if (!window.__louisInstallClickAttached) {
                window.__louisInstallClickAttached = true;
                document.addEventListener('click', (e) => {
                    let targetEl = e.target instanceof Element ? e.target : null;
                    let btn = targetEl ? targetEl.closest('#pwa-install-btn') : null;
                    if (!btn) return;
                    try {
                        const standalone = typeof window.__louisIsStandaloneWindow === 'function'
                            ? window.__louisIsStandaloneWindow()
                            : false;
                        const markedInstalled = (() => {
                            try { return localStorage.getItem('louis_pwa_installed') === 'true'; } catch(_) { return false; }
                        })();
                        if (!standalone && !markedInstalled && window.deferredInstallPrompt) {
                            const promptEvt = window.deferredInstallPrompt;
                            window.__louisPendingInstallPromise = (async () => {
                                try {
                                    await promptEvt.prompt();
                                    let choice = await promptEvt.userChoice;
                                    if (choice && choice.outcome === 'accepted') {
                                        window.deferredInstallPrompt = null;
                                        try { localStorage.setItem('louis_pwa_installed', 'true'); } catch(_) {}
                                        return "install_accepted";
                                    }
                                    return "install_dismissed";
                                } catch(_) {
                                    return "install_fallback";
                                }
                            })();
                        }
                    } catch(_) {}
                }, true);
            }
            "#,
        );
    });

    let is_home = current_route == Route::Home {};
    let is_wish = current_route == Route::Wishlist {};
    let is_shop_active = matches!(
        current_route,
        Route::Shop {} | Route::ShopCategory { .. } | Route::ProductDetail { .. }
    );
    let bag_count = store().cart_count();
    let wish_count = store().wishlist.len();

    rsx! {
        header { class: "ll-nav",
            Link { to: Route::Home {}, class: "ll-brand",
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

            nav { class: "ll-nav-links",
                Link {
                    to: Route::Home {},
                    class: if is_home { "ll-nav-link active" } else { "ll-nav-link" },
                    "Home"
                }
                Link {
                    to: Route::Shop {},
                    class: if is_shop_active { "ll-nav-link active" } else { "ll-nav-link" },
                    "Shop"
                }
                Link {
                    to: Route::Wishlist {},
                    class: if is_wish { "ll-nav-link active" } else { "ll-nav-link" },
                    if wish_count > 0 {
                        "Wishlist ({wish_count})"
                    } else {
                        "Wishlist"
                    }
                }
            }

            div { class: "ll-nav-actions",
                // Country / Currency Selector Pill
                button {
                    r#type: "button",
                    class: "btn-chip",
                    title: "Change Country, State & Currency",
                    style: "font-family: var(--font-mono); font-size: 11px; padding: 7px 11px; white-space: nowrap;",
                    onclick: move |_| store.with_mut(|s| s.region_modal_open = true),
                    "{store().country_code} • {store().country().currency_code}"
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

                // Login / User Profile Pill
                if let Some(user) = auth_user.0() {
                    button {
                        r#type: "button",
                        class: "ll-user-pill",
                        title: "Account",
                        onclick: move |_| {
                            nav.push(Route::Login {});
                        },
                        if let Some(pic) = user.picture.clone() {
                            img {
                                src: "{pic}",
                                alt: "{user.name}",
                                class: "ll-user-avatar",
                                style: "object-fit: cover;",
                            }
                        } else {
                            span { class: "ll-user-avatar", "{user.initials()}" }
                        }
                        span { class: "ll-user-name", "{user.name}" }
                    }
                } else {
                    button {
                        r#type: "button",
                        class: "ll-login-btn",
                        onclick: move |_| auth_modal.0.set(true),
                        "Login"
                    }
                }

                // Exact AirlogCloud-style PWA Install / Uninstall Icon Button
                div { class: "pwa-btn-wrap",
                    button {
                        r#type: "button",
                        id: "pwa-install-btn",
                        class: if is_installed() { "pwa-icon-btn installed" } else { "pwa-icon-btn" },
                        title: if is_installed() { "Uninstall App" } else { "Install App" },
                        aria_label: if is_installed() { "Uninstall App" } else { "Install App" },
                        onclick: move |_| {
                            spawn(async move {
                                let js = r#"
                                    return (async () => {
                                        if (document.activeElement && document.activeElement.blur) {
                                            document.activeElement.blur();
                                        }
                                        let tip = document.getElementById('install-app-tooltip');
                                        if (tip) {
                                            tip.classList.add('tooltip-suppressed');
                                            let parent = tip.parentElement;
                                            if (parent) {
                                                let reset = () => {
                                                    tip.classList.remove('tooltip-suppressed');
                                                    parent.removeEventListener('mouseleave', reset);
                                                    parent.removeEventListener('pointerleave', reset);
                                                };
                                                parent.addEventListener('mouseleave', reset, { once: true });
                                                parent.addEventListener('pointerleave', reset, { once: true });
                                            }
                                        }

                                        const ua = navigator.userAgent || '';
                                        const isIOS = /iPad|iPhone|iPod/.test(ua) && !window.MSStream;
                                        const isAndroid = /Android/i.test(ua);
                                        const isStandalone = typeof window.__louisIsStandaloneWindow === 'function'
                                            ? window.__louisIsStandaloneWindow()
                                            : false;

                                        if (window.__louisPendingInstallPromise) {
                                            const pending = window.__louisPendingInstallPromise;
                                            window.__louisPendingInstallPromise = null;
                                            const outcome = await pending;
                                            if (outcome === 'install_accepted' || outcome === 'install_dismissed') {
                                                return outcome;
                                            }
                                            return isIOS ? "install_ios" : "install_browser";
                                        }

                                        const installed = (typeof window.__louisDetectInstalledPWA === 'function')
                                            ? await window.__louisDetectInstalledPWA()
                                            : (typeof window.isPWAInstalled === 'function' ? window.isPWAInstalled() : false);

                                        if (installed) {
                                            if (isIOS) return "uninstall_ios";
                                            if (isAndroid) return "uninstall_android";
                                            if (isStandalone) return "uninstall_desktop_standalone";
                                            return "uninstall_desktop_browser";
                                        }

                                        if (window.deferredInstallPrompt) {
                                            try {
                                                await window.deferredInstallPrompt.prompt();
                                                let choice = await window.deferredInstallPrompt.userChoice;
                                                if (choice && choice.outcome === 'accepted') {
                                                    window.deferredInstallPrompt = null;
                                                    try { localStorage.setItem('louis_pwa_installed', 'true'); } catch(_) {}
                                                    return "install_accepted";
                                                }
                                                return "install_dismissed";
                                            } catch(e) {}
                                        }

                                        if (isIOS) return "install_ios";
                                        return "install_browser";
                                    })();
                                "#;
                                if let Ok(res) = document::eval(js).await {
                                    match res.as_str() {
                                        Some("install_accepted") => {
                                            is_installed.set(true);
                                        }
                                        Some("install_dismissed") => {}
                                        Some(mode) if mode.starts_with("install_") || mode.starts_with("uninstall_") => {
                                            pwa_guide_modal.set(Some(mode.to_string()));
                                        }
                                        _ => {}
                                    }
                                }
                            });
                        },
                        if is_installed() {
                            svg {
                                width: "18",
                                height: "18",
                                fill: "none",
                                stroke: "currentColor",
                                stroke_width: "2",
                                stroke_linecap: "round",
                                stroke_linejoin: "round",
                                view_box: "0 0 24 24",
                                path { d: "M3 6h18" }
                                path { d: "M8 6V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2" }
                                path { d: "M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6" }
                                line { x1: "10", y1: "11", x2: "10", y2: "17" }
                                line { x1: "14", y1: "11", x2: "14", y2: "17" }
                            }
                        } else {
                            svg {
                                width: "18",
                                height: "18",
                                fill: "currentColor",
                                view_box: "0 0 20 20",
                                path {
                                    d: "M7 16.25V15H3.5c-0.41 0-0.77-0.15-1.06-0.44A1.45 1.45 0 0 1 2 13.5V4.5c0-0.41 0.15-0.77 0.44-1.06A1.44 1.44 0 0 1 3.5 3h6.75c0.21 0 0.39 0.07 0.54 0.22c0.14 0.14 0.22 0.32 0.22 0.53c0 0.21-0.07 0.39-0.21 0.54a0.73 0.73 0 0 1-0.53 0.22H3.5v9h13v-1.75c0-0.21 0.07-0.39 0.22-0.53a0.71 0.71 0 0 1 0.53-0.21c0.21 0 0.39 0.07 0.54 0.22a0.73 0.73 0 0 1 0.22 0.54v1.75c0 0.41-0.15 0.77-0.44 1.06A1.44 1.44 0 0 1 16.5 15H13v1.25c0 0.21-0.07 0.39-0.21 0.54a0.72 0.72 0 0 1-0.53 0.22H7.75c-0.21 0-0.39-0.07-0.53-0.21A0.73 0.73 0 0 1 7 16.25Zm6.75-8.1V3.74c0-0.2 0.07-0.38 0.22-0.52A0.72 0.72 0 0 1 14.5 3c0.21 0 0.39 0.07 0.54 0.22a0.73 0.73 0 0 1 0.22 0.54v4.36l1.17-1.17a0.73 0.73 0 0 1 1.06 0a0.73 0.73 0 0 1 0.23 0.53a0.73 0.73 0 0 1-0.23 0.53L15 10.48a0.7 0.7 0 0 1-0.52 0.23a0.72 0.72 0 0 1-0.53-0.23L11.52 8.04a0.71 0.71 0 0 1-0.22-0.53a0.77 0.77 0 0 1 0.24-0.53a0.73 0.73 0 0 1 1.06 0Z",
                                }
                            }
                        }
                    }

                    div {
                        id: "install-app-tooltip",
                        class: "pwa-tooltip",
                        if is_installed() {
                            "Uninstall App"
                        } else {
                            "Install App"
                        }
                    }
                }
            }
        }

        if let Some(guide_mode) = pwa_guide_modal() {
            {
                let is_uninstall = guide_mode.starts_with("uninstall_");
                let (title, description) = match guide_mode.as_str() {
                    "install_ios" => (
                        "Install LOUIS LAINE",
                        "Tap the Share button in Safari's toolbar, scroll down, and tap \"Add to Home Screen\"."
                    ),
                    "install_browser" => (
                        "Install LOUIS LAINE",
                        "Open your browser menu (⋮) and choose \"Install app\" or \"Add to Home screen\"."
                    ),
                    "uninstall_ios" => (
                        "Uninstall LOUIS LAINE",
                        "Touch and hold the LOUIS LAINE icon on your Home Screen, then tap \"Remove App\" → \"Delete Bookmark\"."
                    ),
                    "uninstall_android" => (
                        "Uninstall LOUIS LAINE",
                        "Touch and hold the LOUIS LAINE app icon on your home screen or app drawer, then tap \"Uninstall\"."
                    ),
                    "uninstall_desktop_standalone" => (
                        "Uninstall LOUIS LAINE",
                        "Click the app window menu (⋮) in the top-right corner and choose \"Uninstall LOUIS LAINE\"."
                    ),
                    _ => (
                        "Uninstall LOUIS LAINE",
                        "Open chrome://apps in your browser, right-click LOUIS LAINE, and choose \"Remove from Chrome\"."
                    ),
                };

                rsx! {
                    div {
                        class: "pwa-modal-backdrop",
                        onclick: move |_| pwa_guide_modal.set(None),
                        div {
                            class: "pwa-modal-card",
                            onclick: move |e| e.stop_propagation(),
                            div { class: "pwa-modal-head",
                                h3 { class: "pwa-modal-title", "{title}" }
                                button {
                                    class: "pwa-modal-close",
                                    onclick: move |_| pwa_guide_modal.set(None),
                                    svg {
                                        width: "16",
                                        height: "16",
                                        fill: "none",
                                        stroke: "currentColor",
                                        stroke_width: "2.5",
                                        stroke_linecap: "round",
                                        stroke_linejoin: "round",
                                        view_box: "0 0 24 24",
                                        path { d: "M18 6L6 18M6 6l12 12" }
                                    }
                                }
                            }
                            p { class: "pwa-modal-desc", "{description}" }
                            div { class: "pwa-modal-actions",
                                if is_uninstall {
                                    button {
                                        class: "btn-pwa-danger",
                                        onclick: move |_| {
                                            pwa_guide_modal.set(None);
                                            is_installed.set(false);
                                            let _ = document::eval(
                                                "try { localStorage.removeItem('louis_pwa_installed'); } catch(_) {}"
                                            );
                                        },
                                        "Mark Uninstalled"
                                    }
                                }
                                button {
                                    class: "btn-gold",
                                    style: "padding: 9px 20px;",
                                    onclick: move |_| pwa_guide_modal.set(None),
                                    "Close"
                                }
                            }
                        }
                    }
                }
            }
        }

        if is_offline() {
            div {
                style: "position: fixed; bottom: 20px; left: 50%; transform: translateX(-50%); z-index: 200; display: flex; align-items: center; gap: 10px; padding: 10px 18px; border-radius: 999px; background: rgba(18,14,22,0.95); border: 1px solid rgba(244,63,94,0.55); color: #f6f0e6; font-size: 12px; letter-spacing: 0.08em; box-shadow: 0 18px 46px rgba(0,0,0,0.65); backdrop-filter: blur(16px);",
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
    }
}

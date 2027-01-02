use dioxus::prelude::*;

use crate::components::state::{escape_js_str, is_valid_email};
use crate::Route;

/// Controls whether the AirlogCloud-style top-right / bottom-sheet auth popup is open.
#[derive(Clone, Copy, PartialEq)]
pub struct AuthModalSignal(pub Signal<bool>);

/// Currently signed-in user session (persisted client-side in `localStorage`).
#[derive(Debug, Clone, PartialEq)]
pub struct AuthUser {
    pub name: String,
    pub email: String,
    pub provider: String,
    pub picture: Option<String>,
}

impl AuthUser {
    pub fn initials(&self) -> String {
        let parts: Vec<&str> = self.name.split_whitespace().collect();
        match parts.as_slice() {
            [first, second, ..] => format!(
                "{}{}",
                first.chars().next().unwrap_or('L'),
                second.chars().next().unwrap_or('L')
            )
            .to_uppercase(),
            [only] => only.chars().take(2).collect::<String>().to_uppercase(),
            [] => self
                .email
                .chars()
                .take(2)
                .collect::<String>()
                .to_uppercase(),
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub struct AuthUserSignal(pub Signal<Option<AuthUser>>);

pub fn clear_user_session(mut auth_user: Signal<Option<AuthUser>>) {
    let _ = document::eval("if (typeof window.__louisClearSession === 'function') { window.__louisClearSession(); } else { try { localStorage.removeItem('louis_user_name'); localStorage.removeItem('louis_user_email'); localStorage.removeItem('louis_user_provider'); localStorage.removeItem('louis_user_picture'); if (window.LouisAndroidBridge && typeof window.LouisAndroidBridge.clearSession === 'function') { window.LouisAndroidBridge.clearSession(); } window.dispatchEvent(new CustomEvent('louis-auth-changed', { detail: null })); } catch(_) {} }");
    auth_user.set(None);
}

fn persist_user_js(user: &AuthUser) -> String {
    let name = escape_js_str(&user.name);
    let email = escape_js_str(&user.email);
    let provider = escape_js_str(&user.provider);
    let picture = escape_js_str(user.picture.as_deref().unwrap_or(""));
    format!(
        "if (typeof window.__louisSaveSession === 'function') {{ window.__louisSaveSession({{ name: '{name}', email: '{email}', provider: '{provider}', picture: '{picture}' }}); }} else {{ try {{ var u = {{ name: '{name}', email: '{email}', provider: '{provider}', picture: '{picture}' }}; localStorage.setItem('louis_user_name', u.name); localStorage.setItem('louis_user_email', u.email); localStorage.setItem('louis_user_provider', u.provider); if (u.picture) {{ localStorage.setItem('louis_user_picture', u.picture); }} else {{ localStorage.removeItem('louis_user_picture'); }} if (window.LouisAndroidBridge && typeof window.LouisAndroidBridge.saveSession === 'function') {{ window.LouisAndroidBridge.saveSession(JSON.stringify(u)); }} window.dispatchEvent(new CustomEvent('louis-auth-changed', {{ detail: u }})); }} catch(_) {{}} }}"
    )
}

/// Shared Google + Email/Password form used by both the popup dialog and the `/login` page.
#[component]
pub fn AuthFormBody(
    on_success: EventHandler<AuthUser>,
    #[props(default)] on_navigate: Option<EventHandler<()>>,
) -> Element {
    let mut is_loading_google = use_signal(|| false);
    let mut is_loading_email = use_signal(|| false);
    let mut is_signup = use_signal(|| false);
    let mut show_password = use_signal(|| false);
    let mut name_input = use_signal(String::new);
    let mut email_input = use_signal(String::new);
    let mut password_input = use_signal(String::new);
    let mut error_msg = use_signal(|| None::<String>);
    let mut info_msg = use_signal(|| None::<String>);

    let start_google_login = move |_| {
        is_loading_google.set(true);
        error_msg.set(None);
        info_msg.set(None);
        spawn(async move {
            let js = r#"
                return (async () => {
                    if (typeof window.triggerGoogleOAuth === 'function') {
                        try {
                            const res = await window.triggerGoogleOAuth();
                            if (res && res.mode === 'popup' && res.user) {
                                const u = res.user;
                                return 'popup\n' + (u.email || '') + '\n' + (u.name || '') + '\n' + (u.picture || '');
                            }
                            return 'redirect';
                        } catch(e) {
                            return 'err\n' + String(e);
                        }
                    }
                    // Native Android in-app WebView Google Sign-In bridge
                    if (typeof window.__louisNativeGoogleSignIn === 'function') {
                        try {
                            const res = await window.__louisNativeGoogleSignIn();
                            if (res && res.email) {
                                const user = {
                                    email: res.email,
                                    name: res.name || res.email.split('@')[0],
                                    provider: res.provider || 'google',
                                    picture: res.picture || ''
                                };
                                if (typeof window.__louisSaveSession === 'function') {
                                    window.__louisSaveSession(user);
                                } else {
                                    try {
                                        localStorage.setItem('louis_user_email', user.email);
                                        localStorage.setItem('louis_user_name', user.name);
                                        localStorage.setItem('louis_user_provider', user.provider);
                                        if (user.picture) {
                                            localStorage.setItem('louis_user_picture', user.picture);
                                        } else {
                                            localStorage.removeItem('louis_user_picture');
                                        }
                                        if (window.LouisAndroidBridge && typeof window.LouisAndroidBridge.saveSession === 'function') {
                                            window.LouisAndroidBridge.saveSession(JSON.stringify(user));
                                        }
                                        window.dispatchEvent(new CustomEvent('louis-auth-changed'));
                                    } catch(_) {}
                                }
                                return 'popup\n' + user.email + '\n' + user.name + '\n' + user.picture;
                            }
                            return 'err\nGoogle Sign-In was cancelled.';
                        } catch(e) {
                            return 'err\n' + String(e);
                        }
                    }
                    return 'err\nGoogle Sign-In is unavailable on this platform. Please sign in with Email below.';
                })();
            "#;
            if let Ok(res) = document::eval(js).await {
                if let Some(raw) = res.as_str() {
                    if raw == "redirect" {
                        info_msg.set(Some("Redirecting to Google Sign-In...".to_string()));
                        return;
                    }
                    if let Some(rest) = raw.strip_prefix("popup\n") {
                        let mut parts = rest.splitn(3, '\n');
                        let email = parts.next().unwrap_or("").to_string();
                        let name = parts.next().unwrap_or("Designer").to_string();
                        let picture = parts
                            .next()
                            .filter(|s| !s.is_empty())
                            .map(|s| s.to_string());
                        is_loading_google.set(false);
                        on_success.call(AuthUser {
                            name,
                            email,
                            provider: "google".to_string(),
                            picture,
                        });
                        return;
                    }
                    if let Some(err) = raw.strip_prefix("err\n") {
                        is_loading_google.set(false);
                        error_msg.set(Some(err.to_string()));
                        return;
                    }
                }
            }
            is_loading_google.set(false);
            error_msg.set(Some("Unable to start Google Sign-In.".to_string()));
        });
    };

    let submit_email_auth = move |e: FormEvent| {
        e.prevent_default();
        error_msg.set(None);
        info_msg.set(None);

        let email = email_input().trim().to_string();
        let password = password_input();
        let raw_name = name_input().trim().to_string();

        if !is_valid_email(&email) {
            error_msg.set(Some("Please enter a valid email address.".to_string()));
            return;
        }
        if password.len() < 6 {
            error_msg.set(Some("Password must be at least 6 characters.".to_string()));
            return;
        }
        if is_signup() && raw_name.is_empty() {
            error_msg.set(Some(
                "Please enter your name to create an account.".to_string(),
            ));
            return;
        }

        is_loading_email.set(true);
        let display_name = if !raw_name.is_empty() {
            raw_name
        } else {
            email
                .split('@')
                .next()
                .unwrap_or("Designer")
                .replace(['.', '_', '-'], " ")
        };

        let user = AuthUser {
            name: display_name,
            email,
            provider: "email".to_string(),
            picture: None,
        };
        let js = persist_user_js(&user);
        let _ = document::eval(&js);
        is_loading_email.set(false);
        on_success.call(user);
    };

    rsx! {
        div {
            h3 { class: "auth-title",
                if is_signup() { "Create your Atelier ID" } else { "Sign in to LOUIS LAINE" }
            }
            p { class: "auth-subtitle",
                "Continue with Google or use your email and password to sync your designs and patterns."
            }
        }

        if let Some(err) = error_msg() {
            div { class: "auth-error",
                svg {
                    width: "16",
                    height: "16",
                    fill: "none",
                    stroke: "currentColor",
                    stroke_width: "2",
                    view_box: "0 0 24 24",
                    style: "flex-shrink: 0;",
                    path {
                        stroke_linecap: "round",
                        stroke_linejoin: "round",
                        d: "M12 9v2m0 4h.01m-6.938 4h13.856c1.54 0 2.502-1.667 1.732-3L13.732 4c-.77-1.333-2.694-1.333-3.464 0L3.34 16c-.77 1.333.192 3 1.732 3z",
                    }
                }
                span { "{err}" }
            }
        }

        if let Some(info) = info_msg() {
            div { class: "auth-info",
                span { "{info}" }
            }
        }

        // Authentic FedCM-style Google Sign-In Button
        button {
            r#type: "button",
            class: "btn-google",
            disabled: is_loading_google() || is_loading_email(),
            onclick: start_google_login,
            if is_loading_google() {
                div { class: "auth-spinner" }
                span { "Connecting to Google..." }
            } else {
                // Official 4-color Google 'G' logo
                svg {
                    width: "18",
                    height: "18",
                    view_box: "0 0 24 24",
                    style: "flex-shrink: 0;",
                    path {
                        d: "M22.56 12.25c0-.78-.07-1.53-.2-2.25H12v4.26h5.92c-.26 1.37-1.04 2.53-2.21 3.31v2.77h3.57c2.08-1.92 3.28-4.74 3.28-8.09z",
                        fill: "#4285F4",
                    }
                    path {
                        d: "M12 23c2.97 0 5.46-.98 7.28-2.66l-3.57-2.77c-.98.66-2.23 1.06-3.71 1.06-2.86 0-5.29-1.93-6.16-4.53H2.18v2.84C3.99 20.53 7.7 23 12 23z",
                        fill: "#34A853",
                    }
                    path {
                        d: "M5.84 14.09c-.22-.66-.35-1.36-.35-2.09s.13-1.43.35-2.09V7.07H2.18C1.43 8.55 1 10.22 1 12s.43 3.45 1.18 4.93l2.85-2.22.81-.62z",
                        fill: "#FBBC05",
                    }
                    path {
                        d: "M12 5.38c1.62 0 3.06.56 4.21 1.64l3.15-3.15C17.45 2.09 14.97 1 12 1 7.7 1 3.99 3.47 2.18 7.07l3.66 2.84c.87-2.6 3.3-4.53 6.16-4.53z",
                        fill: "#EA4335",
                    }
                }
                span { "Continue with Google" }
            }
        }

        div { class: "auth-divider", "OR" }

        // Sign In / Create Account toggle
        div { class: "auth-mode-tabs",
            button {
                r#type: "button",
                class: if !is_signup() { "auth-mode-tab active" } else { "auth-mode-tab" },
                onclick: move |_| {
                    is_signup.set(false);
                    error_msg.set(None);
                },
                "Sign In"
            }
            button {
                r#type: "button",
                class: if is_signup() { "auth-mode-tab active" } else { "auth-mode-tab" },
                onclick: move |_| {
                    is_signup.set(true);
                    error_msg.set(None);
                },
                "Create Account"
            }
        }

        // Email & Password Form
        form { onsubmit: submit_email_auth,
            if is_signup() {
                div { class: "auth-field",
                    label { class: "auth-label", "Full Name" }
                    input {
                        class: "auth-input",
                        r#type: "text",
                        placeholder: "Louis Laine",
                        autocomplete: "name",
                        value: "{name_input}",
                        oninput: move |e| name_input.set(e.value()),
                    }
                }
            }

            div { class: "auth-field",
                label { class: "auth-label", "Email" }
                input {
                    class: "auth-input",
                    r#type: "email",
                    placeholder: "atelier@louis-laine.com",
                    autocomplete: "email",
                    value: "{email_input}",
                    oninput: move |e| email_input.set(e.value()),
                }
            }

            div { class: "auth-field",
                label { class: "auth-label", "Password" }
                div { class: "auth-input-wrap",
                    input {
                        class: "auth-input",
                        style: "padding-right: 40px;",
                        r#type: if show_password() { "text" } else { "password" },
                        placeholder: "••••••••",
                        autocomplete: if is_signup() { "new-password" } else { "current-password" },
                        value: "{password_input}",
                        oninput: move |e| password_input.set(e.value()),
                    }
                    button {
                        r#type: "button",
                        class: "auth-eye-btn",
                        title: if show_password() { "Hide password" } else { "Show password" },
                        onclick: move |_| show_password.set(!show_password()),
                        svg {
                            width: "17",
                            height: "17",
                            fill: "none",
                            stroke: "currentColor",
                            stroke_width: "2",
                            stroke_linecap: "round",
                            stroke_linejoin: "round",
                            view_box: "0 0 24 24",
                            if show_password() {
                                path { d: "M17.94 17.94A10.07 10.07 0 0 1 12 20c-7 0-11-8-11-8a18.45 18.45 0 0 1 5.06-5.94M9.9 4.24A9.12 9.12 0 0 1 12 4c7 0 11 8 11 8a18.5 18.5 0 0 1-2.16 3.19m-6.72-1.07a3 3 0 1 1-4.24-4.24" }
                                line { x1: "1", y1: "1", x2: "23", y2: "23" }
                            } else {
                                path { d: "M1 12s4-8 11-8 11 8 11 8-4 8-11 8-11-8-11-8z" }
                                circle { cx: "12", cy: "12", r: "3" }
                            }
                        }
                    }
                }
            }

            button {
                r#type: "submit",
                class: "btn-gold",
                style: "width: 100%; margin-top: 6px; padding: 12px 20px;",
                disabled: is_loading_email() || is_loading_google(),
                if is_loading_email() {
                    "Signing in..."
                } else if is_signup() {
                    "Create Account"
                } else {
                    "Sign In with Email"
                }
            }
        }

        div { class: "auth-legal",
            "By continuing, you agree to LOUIS LAINE's "
            Link {
                to: Route::Terms {},
                class: "auth-legal-link",
                onclick: move |_| {
                    if let Some(cb) = on_navigate {
                        cb.call(());
                    }
                },
                "Terms & Conditions"
            }
            " and "
            Link {
                to: Route::PrivacyPolicy {},
                class: "auth-legal-link",
                onclick: move |_| {
                    if let Some(cb) = on_navigate {
                        cb.call(());
                    }
                },
                "Privacy Policy"
            }
            "."
        }
    }
}

/// AirlogCloud-style FedCM Popup Dialog:
/// - Desktop: Floating card at top-right
/// - Mobile: Swipeable bottom sheet docked at bottom
/// - Closes on Escape key, backdrop click, X button, or swipe down
#[component]
pub fn AuthPrompt() -> Element {
    let mut auth_modal = use_context::<AuthModalSignal>();
    let mut auth_user = use_context::<AuthUserSignal>();
    let nav = use_navigator();
    let current_route = use_route::<Route>();
    let mut current_route_sig = use_signal(|| current_route.clone());
    if *current_route_sig.peek() != current_route {
        current_route_sig.set(current_route);
    }
    let mut touch_start_y = use_signal(|| None::<f64>);

    // If user is already logged in when auth popup opens, redirect directly to Account page
    use_effect(move || {
        if *auth_modal.0.read() && auth_user.0.read().is_some() {
            auth_modal.0.set(false);
            if !matches!(*current_route_sig.peek(), Route::Account {}) {
                nav.push(Route::Account {});
            }
        }
    });

    // Redirect directly to Account page when native Android Intent auth completes
    use_effect(move || {
        spawn(async move {
            let js = r#"
                const consumeFlag = () => {
                    let open = false;
                    try {
                        if (sessionStorage.getItem('louis_open_account') === '1') {
                            sessionStorage.removeItem('louis_open_account');
                            open = true;
                        }
                        if (window.LouisAndroidBridge && typeof window.LouisAndroidBridge.consumeOpenAccount === 'function') {
                            if (window.LouisAndroidBridge.consumeOpenAccount()) {
                                open = true;
                            }
                        }
                    } catch(_) {}
                    if (open) dioxus.send('open');
                };
                consumeFlag();
                window.addEventListener('louis-open-account', consumeFlag);
            "#;
            let mut eval = document::eval(js);
            while let Ok(msg) = eval.recv::<String>().await {
                if msg == "open" {
                    auth_modal.0.set(false);
                    if !matches!(*current_route_sig.peek(), Route::Account {}) {
                        nav.push(Route::Account {});
                    }
                }
            }
        });
    });

    // Close on Escape key (registered unconditionally before early return)
    use_effect(move || {
        let open_now = *auth_modal.0.read();
        let js = if open_now {
            r#"
                if (window.__louisAuthEscHandler) {
                    window.removeEventListener('keydown', window.__louisAuthEscHandler);
                    window.__louisAuthEscHandler = null;
                }
                if (window.__louisAuthEscResolve) {
                    window.__louisAuthEscResolve(false);
                    window.__louisAuthEscResolve = null;
                }
                return new Promise((resolve) => {
                    window.__louisAuthEscResolve = resolve;
                    window.__louisAuthEscHandler = (e) => {
                        if (e.key === 'Escape') {
                            window.removeEventListener('keydown', window.__louisAuthEscHandler);
                            window.__louisAuthEscHandler = null;
                            window.__louisAuthEscResolve = null;
                            resolve(true);
                        }
                    };
                    window.addEventListener('keydown', window.__louisAuthEscHandler);
                });
            "#
        } else {
            r#"
                if (window.__louisAuthEscHandler) {
                    window.removeEventListener('keydown', window.__louisAuthEscHandler);
                    window.__louisAuthEscHandler = null;
                }
                if (window.__louisAuthEscResolve) {
                    window.__louisAuthEscResolve(false);
                    window.__louisAuthEscResolve = null;
                }
                return false;
            "#
        };
        spawn(async move {
            if let Ok(res) = document::eval(js).await {
                if res.as_bool() == Some(true) {
                    auth_modal.0.set(false);
                }
            }
        });
    });

    if !*auth_modal.0.read() || auth_user.0().is_some() {
        return rsx! {};
    }

    let close_modal = move |_| {
        auth_modal.0.set(false);
    };

    rsx! {
        div {
            class: "auth-popup-anchor",
            onclick: move |e| e.stop_propagation(),

            div {
                class: "auth-popup-card",
                onclick: move |e| e.stop_propagation(),

                // Mobile swipe-down handle
                button {
                    r#type: "button",
                    class: "auth-sheet-handle",
                    title: "Close sign-in prompt",
                    onclick: close_modal,
                    ontouchstart: move |e: TouchEvent| {
                        if let Some(t) = e.touches().first() {
                            touch_start_y.set(Some(t.client_coordinates().y));
                        }
                    },
                    ontouchmove: move |e: TouchEvent| {
                        if let Some(start_y) = touch_start_y() {
                            if let Some(t) = e.touches().first() {
                                if t.client_coordinates().y - start_y > 35.0 {
                                    touch_start_y.set(None);
                                    auth_modal.0.set(false);
                                }
                            }
                        }
                    },
                    ontouchend: move |_| touch_start_y.set(None),
                    div { class: "auth-sheet-bar" }
                }

                // Popup Header: Brand + Close 'X'
                div { class: "auth-header",
                    div { class: "auth-brand",
                        div { class: "auth-brand-icon",
                            svg {
                                view_box: "0 0 100 100",
                                width: "20",
                                height: "20",
                                fill: "none",
                                path {
                                    d: "M 14.83 12.0 L 22.12 12.0 Q 20.91 12.54 20.91 13.89 L 20.91 60.33 L 68.97 60.33 Q 70.32 60.33 70.86 59.11 L 70.86 66.4 Q 70.32 65.19 68.97 65.19 L 16.05 65.19 L 16.05 13.89 Q 16.05 12.54 14.83 12.0 Z M 34.54 33.46 L 41.83 33.46 Q 40.62 34.0 40.62 35.35 L 40.62 81.93 L 83.28 81.93 Q 84.63 81.93 85.17 80.71 L 85.17 88.0 Q 84.63 86.79 83.28 86.79 L 35.76 86.79 L 35.76 35.35 Q 35.76 34.0 34.54 33.46 Z",
                                    fill: "#f0d399",
                                }
                            }
                        }
                        div { class: "auth-brand-meta",
                            span { class: "auth-brand-title", "LOUIS LAINE" }
                            span { class: "auth-brand-domain", "Digital Couture Atelier" }
                        }
                    }

                    button {
                        r#type: "button",
                        class: "pwa-modal-close",
                        title: "Close sign-in prompt",
                        onclick: close_modal,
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

                AuthFormBody {
                    on_success: move |user: AuthUser| {
                        auth_user.0.set(Some(user));
                        auth_modal.0.set(false);
                        nav.push(Route::Account {});
                    },
                    on_navigate: move |_| {
                        auth_modal.0.set(false);
                    },
                }
            }
        }
    }
}

use dioxus::prelude::*;

use crate::components::auth_prompt::AuthModalSignal;
use crate::components::state::{is_valid_email, StoreState};
use crate::Route;

/// Professional Material 3 Contact & Client Concierge page for LOUIS LAINE.
#[component]
pub fn Contact() -> Element {
    let mut store = use_context::<Signal<StoreState>>();
    let mut auth_modal = use_context::<AuthModalSignal>();
    let mut full_name = use_signal(String::new);
    let mut email = use_signal(String::new);
    let mut topic = use_signal(|| "Order Inquiry".to_string());
    let mut message = use_signal(String::new);
    let mut error_msg = use_signal(|| None::<String>);
    let mut submitted = use_signal(|| false);

    let submit_form = move |e: FormEvent| {
        e.prevent_default();
        if full_name().trim().is_empty() || !is_valid_email(&email()) || message().trim().len() < 10
        {
            error_msg.set(Some(
                "Please enter your name, a valid email address, and a message (at least 10 characters)."
                    .to_string(),
            ));
            return;
        }
        error_msg.set(None);
        submitted.set(true);
        store.with_mut(|st| {
            st.toast = Some("Message sent to LOUIS LAINE Concierge".to_string());
        });
    };

    let topics = [
        "Order Inquiry",
        "Sizing & Fit",
        "Returns & Exchanges",
        "Private Styling",
        "Other",
    ];

    rsx! {
        main { class: "md3-contact-page",
            header { class: "md3-contact-hero",
                span { class: "md3-contact-eyebrow", "Client Concierge" }
                h1 { class: "md3-contact-title", "Contact LOUIS LAINE" }
                p { class: "md3-contact-subtitle",
                    "Questions about an order, sizing, fabrics, or private client services? Our atelier team typically responds within one business day."
                }
            }

            div { class: "md3-contact-grid",
                // Left column: Material 3 info cards
                section { class: "md3-contact-info-col",
                    div { class: "md3-contact-card",
                        div { class: "md3-contact-icon-badge",
                            svg {
                                width: "22",
                                height: "22",
                                view_box: "0 0 24 24",
                                fill: "none",
                                stroke: "currentColor",
                                stroke_width: "1.9",
                                stroke_linecap: "round",
                                stroke_linejoin: "round",
                                rect { x: "2", y: "4", width: "20", height: "16", rx: "2" }
                                path { d: "M22 7l-10 6L2 7" }
                            }
                        }
                        div { class: "md3-contact-card-body",
                            span { class: "md3-contact-card-label", "Email Concierge" }
                            a {
                                href: "mailto:kumarankit12142000@gmail.com",
                                class: "md3-contact-card-value",
                                "kumarankit12142000@gmail.com"
                            }
                            span { class: "md3-contact-card-hint", "Replies within 24 hours" }
                        }
                    }

                    div { class: "md3-contact-card",
                        div { class: "md3-contact-icon-badge",
                            svg {
                                width: "22",
                                height: "22",
                                view_box: "0 0 24 24",
                                fill: "none",
                                stroke: "currentColor",
                                stroke_width: "1.9",
                                stroke_linecap: "round",
                                stroke_linejoin: "round",
                                path { d: "M22 16.92v3a2 2 0 0 1-2.18 2 19.79 19.79 0 0 1-8.63-3.07 19.5 19.5 0 0 1-6-6 19.79 19.79 0 0 1-3.07-8.67A2 2 0 0 1 4.11 2h3a2 2 0 0 1 2 1.72c.127.96.361 1.903.7 2.81a2 2 0 0 1-.45 2.11L8.09 9.91a16 16 0 0 0 6 6l1.27-1.27a2 2 0 0 1 2.11-.45c.907.339 1.85.573 2.81.7A2 2 0 0 1 22 16.92z" }
                            }
                        }
                        div { class: "md3-contact-card-body",
                            span { class: "md3-contact-card-label", "Client Care Line" }
                            span { class: "md3-contact-card-value", "+91 22 4000 2027" }
                            span { class: "md3-contact-card-hint", "Mon–Sat, 10:00 AM – 6:00 PM IST" }
                        }
                    }

                    div { class: "md3-contact-card",
                        div { class: "md3-contact-icon-badge",
                            svg {
                                width: "22",
                                height: "22",
                                view_box: "0 0 24 24",
                                fill: "none",
                                stroke: "currentColor",
                                stroke_width: "1.9",
                                stroke_linecap: "round",
                                stroke_linejoin: "round",
                                path { d: "M21 10c0 7-9 13-9 13s-9-6-9-13a9 9 0 0 1 18 0z" }
                                circle { cx: "12", cy: "10", r: "3" }
                            }
                        }
                        div { class: "md3-contact-card-body",
                            span { class: "md3-contact-card-label", "Flagship Atelier" }
                            span { class: "md3-contact-card-value", "Main Road, PNB Market, Karolbagh" }
                            span { class: "md3-contact-card-hint", "New Delhi, Delhi, 110005" }
                        }
                    }

                    div { class: "md3-contact-card",
                        div { class: "md3-contact-icon-badge",
                            svg {
                                width: "22",
                                height: "22",
                                view_box: "0 0 24 24",
                                fill: "none",
                                stroke: "currentColor",
                                stroke_width: "1.9",
                                stroke_linecap: "round",
                                stroke_linejoin: "round",
                                circle { cx: "12", cy: "12", r: "10" }
                                polyline { points: "12 6 12 12 16 14" }
                            }
                        }
                        div { class: "md3-contact-card-body",
                            span { class: "md3-contact-card-label", "Atelier Hours" }
                            span { class: "md3-contact-card-value", "Mon – Sat" }
                            span { class: "md3-contact-card-hint", "10:00 AM – 6:00 PM IST • Sun Closed" }
                        }
                    }
                }

                // Right column: Material 3 Elevated Form Card
                section { class: "md3-contact-form-surface",
                    if submitted() {
                        div { class: "md3-contact-success",
                            div { class: "order-check-circle", "✓" }
                            h2 { class: "md3-contact-form-title", style: "text-align: center;", "Message Received" }
                            p { class: "md3-contact-subtitle", style: "text-align: center; margin: 0 auto 20px;",
                                "Thank you, {full_name()}. Our concierge team will reply to {email()} shortly regarding {topic()}."
                            }
                            div { style: "display: flex; gap: 10px; justify-content: center; flex-wrap: wrap;",
                                button {
                                    r#type: "button",
                                    class: "md3-filled-btn",
                                    onclick: move |_| {
                                        full_name.set(String::new());
                                        email.set(String::new());
                                        message.set(String::new());
                                        submitted.set(false);
                                    },
                                    "Send Another Message"
                                }
                                Link { to: Route::CategoryPage {}, class: "md3-text-btn", style: "display: inline-flex; align-items: center; text-decoration: none;", "Explore Categories" }
                            }
                        }
                    } else {
                        form { class: "md3-contact-form", onsubmit: submit_form,
                            div {
                                h2 { class: "md3-contact-form-title", "Send a Message" }
                                p { class: "md3-contact-form-desc", "Share your question and our team will assist you promptly." }
                            }

                            if let Some(err) = error_msg() {
                                div { class: "auth-error", "{err}" }
                            }

                            div { class: "md3-contact-row-2",
                                div { class: "md3-input-wrap",
                                    label { r#for: "contact-name", class: "md3-outlined-label md3-form-label", "Full Name" }
                                    input {
                                        id: "contact-name",
                                        class: "md3-outlined-input",
                                        r#type: "text",
                                        placeholder: "Your full name",
                                        value: "{full_name}",
                                        oninput: move |e| full_name.set(e.value()),
                                    }
                                }
                                div { class: "md3-input-wrap",
                                    label { r#for: "contact-email", class: "md3-outlined-label md3-form-label", "Email Address" }
                                    input {
                                        id: "contact-email",
                                        class: "md3-outlined-input",
                                        r#type: "email",
                                        placeholder: "you@example.com",
                                        value: "{email}",
                                        oninput: move |e| email.set(e.value()),
                                    }
                                }
                            }

                            div { class: "md3-topic-group",
                                span { class: "md3-topic-label", "Topic" }
                                div { class: "md3-chip-row",
                                    for t in topics {
                                        button {
                                            r#type: "button",
                                            class: if topic() == t { "md3-filter-chip active" } else { "md3-filter-chip" },
                                            onclick: move |_| topic.set(t.to_string()),
                                            "{t}"
                                        }
                                    }
                                }
                            }

                            div { class: "md3-input-wrap",
                                label { r#for: "contact-msg", class: "md3-outlined-label md3-form-label", "Message" }
                                textarea {
                                    id: "contact-msg",
                                    class: "md3-outlined-textarea",
                                    rows: "5",
                                    placeholder: "How can our atelier team help you?",
                                    value: "{message}",
                                    oninput: move |e| message.set(e.value()),
                                }
                            }

                            div { class: "md3-contact-actions",
                                Link {
                                    to: Route::Home {},
                                    class: "md3-text-btn",
                                    style: "display: inline-flex; align-items: center; text-decoration: none;",
                                    "Back to Home"
                                }
                                button {
                                    r#type: "submit",
                                    class: "md3-filled-btn",
                                    "Send Message"
                                }
                            }
                        }
                    }
                }
            }
        }

        footer { class: "ll-footer",
            span { "© 2027 LOUIS LAINE — Ready-to-Wear E-Commerce" }
            div { class: "ll-footer-links",
                Link { to: Route::CategoryPage {}, class: "ll-footer-link", "Category" }
                Link { to: Route::Wishlist {}, class: "ll-footer-link", "Wishlist" }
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

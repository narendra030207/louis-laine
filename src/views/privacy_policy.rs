use dioxus::prelude::*;

use crate::Route;

#[component]
pub fn PrivacyPolicy() -> Element {
    rsx! {
        main { class: "legal-page",
            header { class: "legal-hero",
                div { class: "section-eyebrow", "LOUIS LAINE • Legal Documentation" }
                h1 { class: "legal-title", "Privacy Policy" }
                div { class: "legal-meta",
                    span { "Effective Date: December 21, 2027" }
                    span { "•" }
                    span { "Last Updated: December 21, 2027" }
                    span { "•" }
                    span { "Digital Couture Atelier" }
                }
            }

            section { class: "legal-card",
                h2 { class: "legal-section-title",
                    span { class: "legal-section-num", "01" }
                    "Overview"
                }
                p { class: "legal-text",
                    "LOUIS LAINE (\"we\", \"our\", or \"us\") respects your privacy and is committed to protecting your personal information. This Privacy Policy explains what information we collect, how we use it, and the choices you have when using our web application, Progressive Web App (PWA), fashion design Atelier, Runway mode, and Pattern Lab."
                }
            }

            section { class: "legal-card",
                h2 { class: "legal-section-title",
                    span { class: "legal-section-num", "02" }
                    "Information We Collect"
                }
                p { class: "legal-text",
                    "We minimize data collection to only what is necessary to provide and improve your design experience:"
                }
                ul { class: "legal-list",
                    li { "Account & Sign-In Data: When you sign in with Email & Password or Continue with Google, we store your display name, email address, and authentication provider." }
                    li { "Local Preferences & Session State: Stored in your browser's localStorage (such as your active login profile and PWA installation status) so the app remembers your workspace." }
                    li { "Design & Pattern Outputs: Garment configurations, PNG snapshots, SVG patterns, and JSON tech packs are generated locally inside your browser via Rust/WebAssembly and downloaded directly to your device." }
                }
            }

            section { class: "legal-card",
                h2 { class: "legal-section-title",
                    span { class: "legal-section-num", "03" }
                    "How We Use Your Information"
                }
                ul { class: "legal-list",
                    li { "To authenticate your Atelier session and personalize your workspace." }
                    li { "To support seamless offline/online detection and PWA installation state." }
                    li { "To maintain reliability, security, and performance of the application." }
                }
                p { class: "legal-text", style: "margin-top: 12px;",
                    "We do not sell, rent, or trade your personal information to third parties for advertising or marketing purposes."
                }
            }

            section { class: "legal-card",
                h2 { class: "legal-section-title",
                    span { class: "legal-section-num", "04" }
                    "Google Sign-In & Third-Party Services"
                }
                p { class: "legal-text",
                    "If you choose \"Continue with Google\", authentication is handled securely through Google's OAuth interface. We only request basic identity fields (name, email address, and profile image if available) strictly to identify your account inside LOUIS LAINE, in compliance with Google API Services User Data Policy."
                }
            }

            section { class: "legal-card",
                h2 { class: "legal-section-title",
                    span { class: "legal-section-num", "05" }
                    "Service Worker, Caching & Offline Mode"
                }
                p { class: "legal-text",
                    "LOUIS LAINE uses an online-first Service Worker so application updates load immediately. We do not cache personal data or private account payloads inside the Service Worker cache. When your internet connection is unavailable, a self-contained offline status screen is displayed until connectivity returns."
                }
            }

            section { class: "legal-card",
                h2 { class: "legal-section-title",
                    span { class: "legal-section-num", "06" }
                    "Data Retention & Your Rights"
                }
                p { class: "legal-text",
                    "You may sign out at any time from the account page (/login) to remove your local session, or clear your browser's site data to erase all locally stored preferences. Depending on your jurisdiction, you may have rights to access, correct, or delete personal data associated with your account."
                }
            }

            section { class: "legal-card",
                h2 { class: "legal-section-title",
                    span { class: "legal-section-num", "07" }
                    "Security & Updates"
                }
                p { class: "legal-text",
                    "We apply industry-standard browser security headers and run core graphics and pattern computations client-side in WebAssembly. We may update this Privacy Policy periodically; any material changes will be reflected by the \"Last Updated\" date above."
                }
            }

            section { class: "legal-card",
                h2 { class: "legal-section-title",
                    span { class: "legal-section-num", "08" }
                    "Contact Us"
                }
                p { class: "legal-text",
                    "If you have any questions about this Privacy Policy or how your data is handled, please contact the LOUIS LAINE atelier team at "
                    a {
                        href: "mailto:privacy@louis-laine.com",
                        class: "auth-legal-link",
                        "privacy@louis-laine.com"
                    }
                    "."
                }
            }

            nav { class: "legal-footer-nav",
                Link { to: Route::Home {}, class: "btn-ghost", "Back to Home" }
                Link { to: Route::Terms {}, class: "btn-gold", "View Terms & Conditions" }
            }
        }
    }
}

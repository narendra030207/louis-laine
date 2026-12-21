use dioxus::prelude::*;

use crate::Route;

#[component]
pub fn Terms() -> Element {
    rsx! {
        main { class: "legal-page",
            header { class: "legal-hero",
                div { class: "section-eyebrow", "LOUIS LAINE • Legal Documentation" }
                h1 { class: "legal-title", "Terms & Conditions" }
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
                    "Acceptance of Terms"
                }
                p { class: "legal-text",
                    "By accessing or using LOUIS LAINE (including our web application, Atelier Studio, Runway Mode, Pattern Lab, and Progressive Web App), you agree to be bound by these Terms and Conditions. If you do not agree to these terms, please refrain from using the service."
                }
            }

            section { class: "legal-card",
                h2 { class: "legal-section-title",
                    span { class: "legal-section-num", "02" }
                    "Use of the Service"
                }
                p { class: "legal-text",
                    "You may use LOUIS LAINE for lawful personal, educational, and commercial fashion design workflows. You agree not to:"
                }
                ul { class: "legal-list",
                    li { "Attempt to disrupt, reverse-engineer, or interfere with the application's security, servers, or Service Worker." }
                    li { "Use the platform to distribute malicious code, spam, or unlawful content." }
                    li { "Misrepresent your identity when creating an account or signing in." }
                }
            }

            section { class: "legal-card",
                h2 { class: "legal-section-title",
                    span { class: "legal-section-num", "03" }
                    "Accounts & Authentication"
                }
                p { class: "legal-text",
                    "When you create an Atelier ID using Email & Password or Continue with Google, you are responsible for maintaining the confidentiality of your credentials and for all activity conducted under your session. We reserve the right to suspend accounts that violate these terms."
                }
            }

            section { class: "legal-card",
                h2 { class: "legal-section-title",
                    span { class: "legal-section-num", "04" }
                    "Intellectual Property & Your Designs"
                }
                p { class: "legal-text",
                    "All LOUIS LAINE branding, the \"LL\" monogram crest, user interface design, Rust/WebAssembly cloth simulation engine, procedural shaders, and source code remain the exclusive property of LOUIS LAINE. Original garment configurations, exported PNG renders, SVG sewing patterns, and JSON tech packs that you create belong to you."
                }
            }

            section { class: "legal-card",
                h2 { class: "legal-section-title",
                    span { class: "legal-section-num", "05" }
                    "Pattern Lab & Simulation Disclaimer"
                }
                p { class: "legal-text",
                    "Real-time cloth physics simulations and parametric SVG sewing patterns are provided as creative visualization and drafting aids. Always test-fit a muslin or toile prototype and verify graded measurements before cutting final production fabrics."
                }
            }

            section { class: "legal-card",
                h2 { class: "legal-section-title",
                    span { class: "legal-section-num", "06" }
                    "Availability & Warranty Disclaimer"
                }
                p { class: "legal-text",
                    "The service is provided on an \"as is\" and \"as available\" basis without warranties of any kind, whether express or implied. While we strive for smooth 60fps performance and continuous uptime, we do not guarantee uninterrupted or error-free operation across all devices and browsers."
                }
            }

            section { class: "legal-card",
                h2 { class: "legal-section-title",
                    span { class: "legal-section-num", "07" }
                    "Limitation of Liability"
                }
                p { class: "legal-text",
                    "To the fullest extent permitted by applicable law, LOUIS LAINE shall not be liable for any indirect, incidental, special, or consequential damages arising from your use of, or inability to use, the application or any exported assets."
                }
            }

            section { class: "legal-card",
                h2 { class: "legal-section-title",
                    span { class: "legal-section-num", "08" }
                    "Changes & Contact"
                }
                p { class: "legal-text",
                    "We may revise these Terms & Conditions from time to time. Continued use of LOUIS LAINE after changes are posted constitutes acceptance of the updated terms. For legal inquiries, contact "
                    a {
                        href: "mailto:legal@louis-laine.com",
                        class: "auth-legal-link",
                        "legal@louis-laine.com"
                    }
                    "."
                }
            }

            nav { class: "legal-footer-nav",
                Link { to: Route::Home {}, class: "btn-ghost", "Back to Home" }
                Link { to: Route::PrivacyPolicy {}, class: "btn-gold", "View Privacy Policy" }
            }
        }
    }
}

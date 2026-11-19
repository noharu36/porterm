use leptos::*;

use super::profile::Profile;

struct ContactLink {
    label: &'static str,
    display: &'static str,
    href: &'static str,
}

const CONTACT_LINKS: &[ContactLink] = &[
    ContactLink {
        label: "Github",
        display: "github.com/noharu36",
        href: "https://github.com/noharu36",
    },
    ContactLink {
        label: "Twitter(X)",
        display: "@pieceofharuki",
        href: "https://x.com/pieceofharuki",
    },
    ContactLink {
        label: "Speaker Deck",
        display: "speakerdeck.com/noharu36",
        href: "https://speakerdeck.com/noharu36",
    },
];

#[component]
pub fn AboutSection() -> impl IntoView {
    view! {
        <div class="harukun-about-section">
            <Profile />

            <div class="harukun-contact-block">
                <h2 class="harukun-section-heading">"Contact Me"</h2>
                <div class="harukun-contact-grid">
                    {CONTACT_LINKS.iter().map(|item| {
                        view! {
                            <a
                                class="harukun-contact-card"
                                href=item.href
                                target="_blank"
                                rel="noopener noreferrer"
                            >
                                <span class="harukun-contact-label">{item.label}</span>
                                <span class="harukun-contact-value">{item.display}</span>
                            </a>
                        }
                    }).collect_view()}
                </div>
            </div>
        </div>
    }
}

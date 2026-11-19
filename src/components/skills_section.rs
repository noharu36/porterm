use leptos::*;

use super::icons::{nix_icon, rust_icon};

#[derive(Clone, Copy)]
enum SkillTier {
    Tier1, // 3years (largest)
    Tier2, // 2years
    Tier3, // baseline (no note)
    Tier4, // just a little
    Tier5, // with AI (smallest)
}

impl SkillTier {
    fn class_name(self) -> &'static str {
        match self {
            SkillTier::Tier1 => "skill-pill tier-1",
            SkillTier::Tier2 => "skill-pill tier-2",
            SkillTier::Tier3 => "skill-pill tier-3",
            SkillTier::Tier4 => "skill-pill tier-4",
            SkillTier::Tier5 => "skill-pill tier-5",
        }
    }
}

#[derive(Clone, Copy)]
enum SkillIcon {
    Rust,
    Go,
    Haskell,
    Nix,
    Docker,
    GoogleCloud,
    Cloudflare,
    Postgresql,
    Mongodb,
    TypeScript,
    Gemini,
}

#[derive(Clone, Copy)]
struct SkillDef {
    name: &'static str,
    note: Option<&'static str>,
    tier: SkillTier,
    icon: SkillIcon,
    accent: &'static str,
}

const SKILLS: &[SkillDef] = &[
    SkillDef {
        name: "Rust",
        note: Some("3years"),
        tier: SkillTier::Tier1,
        icon: SkillIcon::Rust,
        accent: "#fe8019",
    },
    SkillDef {
        name: "Go",
        note: Some("2years"),
        tier: SkillTier::Tier2,
        icon: SkillIcon::Go,
        accent: "#83a598",
    },
    SkillDef {
        name: "haskell",
        note: Some("2years"),
        tier: SkillTier::Tier2,
        icon: SkillIcon::Haskell,
        accent: "#d3869b",
    },
    SkillDef {
        name: "nix",
        note: Some("2years"),
        tier: SkillTier::Tier2,
        icon: SkillIcon::Nix,
        accent: "#83a598",
    },
    SkillDef {
        name: "docker",
        note: None,
        tier: SkillTier::Tier3,
        icon: SkillIcon::Docker,
        accent: "#83a598",
    },
    SkillDef {
        name: "google cloud",
        note: None,
        tier: SkillTier::Tier3,
        icon: SkillIcon::GoogleCloud,
        accent: "#fabd2f",
    },
    SkillDef {
        name: "cloudflare",
        note: None,
        tier: SkillTier::Tier3,
        icon: SkillIcon::Cloudflare,
        accent: "#fe8019",
    },
    SkillDef {
        name: "PostgreSQL",
        note: None,
        tier: SkillTier::Tier3,
        icon: SkillIcon::Postgresql,
        accent: "#83a598",
    },
    SkillDef {
        name: "mongoDB",
        note: None,
        tier: SkillTier::Tier3,
        icon: SkillIcon::Mongodb,
        accent: "#b8bb26",
    },
    SkillDef {
        name: "TS",
        note: Some("just a little"),
        tier: SkillTier::Tier4,
        icon: SkillIcon::TypeScript,
        accent: "#83a598",
    },
    SkillDef {
        name: "another language",
        note: Some("with AI"),
        tier: SkillTier::Tier5,
        icon: SkillIcon::Gemini,
        accent: "#d3869b",
    },
];

fn render_skill_icon(icon: SkillIcon) -> impl IntoView {
    match icon {
        SkillIcon::Rust => rust_icon("skill-icon").into_view(),
        SkillIcon::Go => view! {
            <svg class="skill-icon" viewBox="0 0 24 24" aria-hidden="true">
                <path
                    fill="currentColor"
                    d="M2.2 9.4h4.1v1.3H2.2V9.4zm-.9 2.3h4.3V13H1.3v-1.3zm1.3 2.3h3.6v1.3H2.6V14zM12 7.2c-2.8 0-4.8 1.9-4.8 4.8s1.9 4.8 4.8 4.8c1.9 0 3.3-.8 4-2.1v-3.1h-3.9v1.8h1.8c-.3.8-1 1.3-1.9 1.3-1.4 0-2.3-1-2.3-2.7s.9-2.7 2.3-2.7c.9 0 1.6.4 2 1.1l2-1.1c-.8-1.3-2.2-2.1-4-2.1zm7.7 0c-2.3 0-3.8 1.9-3.8 4.8s1.5 4.8 3.8 4.8 3.8-1.9 3.8-4.8-1.5-4.8-3.8-4.8zm0 2c1 0 1.6 1 1.6 2.8s-.6 2.8-1.6 2.8-1.6-1-1.6-2.8.6-2.8 1.6-2.8z"
                />
            </svg>
        }
        .into_view(),
        SkillIcon::Haskell => view! {
            <svg class="skill-icon" viewBox="0 0 24 24" aria-hidden="true">
                <path
                    fill="currentColor"
                    d="M2 5h3.5l4.4 7-4.4 7H2l4.4-7L2 5zm5.4 0h3.5l8.8 14h-3.5l-2.7-4.4L10.9 19H7.4l4.4-7L7.4 5zm8.2 4.3H22v2.1h-5.1l-1.3-2.1zm2.3 3.7H22v2.1h-2.8L17.9 13z"
                />
            </svg>
        }
        .into_view(),
        SkillIcon::Nix => nix_icon("skill-icon").into_view(),
        SkillIcon::Docker => view! {
            <svg class="skill-icon" viewBox="0 0 24 24" aria-hidden="true">
                <path
                    fill="currentColor"
                    d="M13 6h2.2v2H13V6zm-2.7 0h2.2v2h-2.2V6zm-2.7 0h2.2v2H7.6V6zm5.4 2.5h2.2v2H13v-2zm-2.7 0h2.2v2h-2.2v-2zm-2.7 0h2.2v2H7.6v-2zm-2.7 0h2.2v2H4.9v-2zm14.9 1.6c-.4-.3-1.4-.4-2.1-.2-.1-.9-.7-1.7-1.4-2.3l-.3-.2-.2.3c-.4.6-.5 1.6-.1 2.4.2.4.5.7.9 1H2.4c-.3 1.9.3 4.3 1.7 5.8 1.3 1.4 3.2 2.1 5.6 2.1 5.3 0 9.3-2.4 11.1-6.8.7 0 2.3 0 3.1-1.5.1-.1.2-.4.3-.6l-.3-.2c-.6-.4-1.4-.5-2.1-.3z"
                />
            </svg>
        }
        .into_view(),
        SkillIcon::GoogleCloud => view! {
            <svg class="skill-icon" viewBox="0 0 24 24" aria-hidden="true">
                <path
                    fill="#fb4934"
                    d="M15.4 7.7A5.6 5.6 0 0 0 7.1 9.1l1.9 1.9a3 3 0 0 1 4.6-.5l1.8-2.8z"
                />
                <path
                    fill="#83a598"
                    d="M15.4 7.7l-1.8 2.8A3 3 0 0 1 16 13.4h2.8a5.6 5.6 0 0 0-3.4-5.7z"
                />
                <path
                    fill="#b8bb26"
                    d="M7.6 18h8.4v-2.7H7.6V18z"
                />
                <path
                    fill="#fabd2f"
                    d="M7.6 15.3A2.7 2.7 0 0 1 7.6 10l-1.7-1.7A5.3 5.3 0 0 0 7.6 18v-2.7z"
                />
                <path
                    fill="#83a598"
                    d="M16 18h1.5a3.8 3.8 0 0 0 .8-7.5l-1.2 2.4a1.4 1.4 0 0 1-1.1 2.4V18z"
                />
            </svg>
        }
        .into_view(),
        SkillIcon::Cloudflare => view! {
            <svg class="skill-icon" viewBox="0 0 24 24" aria-hidden="true">
                <path
                    fill="currentColor"
                    d="M17.3 17.5H6.2a3.3 3.3 0 0 1-.4-6.6 4.7 4.7 0 0 1 8.9-1.1 3.1 3.1 0 0 1 3.6 2.5 2.7 2.7 0 0 1-.9 5.2zm2.9-3.9a1.8 1.8 0 0 1 2.1 1.8c0 1-.8 1.8-1.8 1.8h-.7a2.8 2.8 0 0 0 .4-3.6z"
                />
            </svg>
        }
        .into_view(),
        SkillIcon::Postgresql => view! {
            <svg class="skill-icon" viewBox="0 0 24 24" aria-hidden="true">
                <g fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round">
                    <path d="M12 5.2c-2.6 0-4.4 1.3-5.1 3.3-.6 1.7-.3 4 .6 5.5.8 1.3 2 1.8 2.7 1.8.6 0 1-.3 1.2-.8v4.2c0 1.2.8 2 1.9 2s1.8-.8 1.8-1.9v-1.2" />
                    <path d="M12 5.2c2.6 0 4.4 1.3 5.1 3.3.6 1.7.3 4-.6 5.5-.8 1.3-2 1.8-2.7 1.8" />
                    <path d="M6.7 8.4C5.2 7.2 3.3 7.8 3 9.7c-.3 1.8.7 4 2.5 4.4" />
                    <path d="M17.3 8.4c1.5-1.2 3.4-.6 3.7 1.3.3 1.8-.7 4-2.5 4.4" />
                    <circle cx="10.1" cy="10.2" r="0.7" fill="currentColor" stroke="none" />
                    <circle cx="13.9" cy="10.2" r="0.7" fill="currentColor" stroke="none" />
                </g>
            </svg>
        }
        .into_view(),
        SkillIcon::Mongodb => view! {
            <svg class="skill-icon" viewBox="0 0 24 24" aria-hidden="true">
                <path
                    fill="currentColor"
                    d="M12 2.2c-.3.9-4.7 5.2-4.7 10.6 0 3.7 2.2 6.2 4.1 7.2l.6 1.8.6-1.8c1.9-1 4.1-3.5 4.1-7.2 0-5.4-4.4-9.7-4.7-10.6zm0 16.4V8.5c.7 1.8 1.4 4.1 1.4 6.2 0 1.7-.5 3-1.4 3.9z"
                />
            </svg>
        }
        .into_view(),
        SkillIcon::TypeScript => view! {
            <svg class="skill-icon" viewBox="0 0 24 24" aria-hidden="true">
                <rect x="2.5" y="2.5" width="19" height="19" rx="3" fill="currentColor" />
                <path
                    fill="#141617"
                    d="M7.6 11.7h5.2v1.6h-1.8v6.2H9.3v-6.2H7.6v-1.6zm6.5 5.4c.5.4 1.2.7 1.9.7.7 0 1.1-.3 1.1-.7 0-.5-.4-.7-1.4-1.1-1.3-.5-2-1.1-2-2.3 0-1.4 1.1-2.3 2.8-2.3.9 0 1.6.2 2.2.5l-.5 1.4c-.5-.3-1.1-.4-1.7-.4-.6 0-1 .3-1 .6 0 .4.4.6 1.4 1 1.4.5 2.1 1.2 2.1 2.4 0 1.4-1.1 2.4-3 2.4-.9 0-1.9-.3-2.5-.7l.6-1.5z"
                />
            </svg>
        }
        .into_view(),
        SkillIcon::Gemini => view! {
            <svg class="skill-icon" viewBox="0 0 24 24" aria-hidden="true">
                <defs>
                    <linearGradient id="gemini-grad" x1="0%" y1="0%" x2="100%" y2="100%">
                        <stop offset="0%" stop-color="#83a598" />
                        <stop offset="55%" stop-color="#d3869b" />
                        <stop offset="100%" stop-color="#fe8019" />
                    </linearGradient>
                </defs>
                <path
                    fill="url(#gemini-grad)"
                    d="M12 1.5C12 7.3 16.7 12 22.5 12C16.7 12 12 16.7 12 22.5C12 16.7 7.3 12 1.5 12C7.3 12 12 7.3 12 1.5Z"
                />
            </svg>
        }
        .into_view(),
    }
}

#[component]
pub fn SkillsSection() -> impl IntoView {
    view! {
        <div class="harukun-skills-section">
            <div class="skills-cloud">
                {SKILLS.iter().map(|skill| {
                    let style = format!("--skill-accent: {};", skill.accent);
                    view! {
                        <div class=skill.tier.class_name() style=style>
                            {render_skill_icon(skill.icon)}
                            <div class="skill-label-group">
                                <span class="skill-name">{skill.name}</span>
                                {skill.note.map(|n| view! {
                                    <span class="skill-note">{format!("({})", n)}</span>
                                })}
                            </div>
                        </div>
                    }
                }).collect_view()}
            </div>
        </div>
    }
}

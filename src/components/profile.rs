use leptos::*;

use super::icons::{cigarettes_icon, nix_icon, rust_icon};

struct FavoriteEntry {
    field: &'static str,
    name: &'static str,
    accent: &'static str,
    icon: View,
}

#[component]
pub fn Profile() -> impl IntoView {
    let favorites = vec![
        FavoriteEntry {
            field: "lang",
            name: "Rust",
            accent: "#fe8019",
            icon: rust_icon("favorite-icon").into_view(),
        },
        FavoriteEntry {
            field: "system",
            name: "Nix",
            accent: "#83a598",
            icon: nix_icon("favorite-icon").into_view(),
        },
        FavoriteEntry {
            field: "rpg",
            name: "Granblue Fantasy",
            accent: "#8ec07c",
            icon: view! {
                <img
                    src="/assets/icons/granblue_fantasy.png"
                    class="favorite-icon favorite-icon-img"
                    alt="Granblue Fantasy"
                />
            }
            .into_view(),
        },
        FavoriteEntry {
            field: "strategy",
            name: "Arknights",
            accent: "#fbf1c7",
            icon: view! {
                <span class="favorite-icon favorite-emoji-icon" aria-hidden="true">
                    "♜\u{20e4}"
                </span>
            }
            .into_view(),
        },
        FavoriteEntry {
            field: "chill",
            name: "Cigarettes",
            accent: "#d3869b",
            icon: cigarettes_icon("favorite-icon").into_view(),
        },
    ];

    view! {
        <div class="profile-container">
            <div class="profile-image-container">
                <img src="assets/icon.jpeg" class="profile-image" alt="Profile Avatar" />
            </div>
            <div class="info-list">
                <div class="info-item" style="border: none; margin-bottom: 5px;">
                    <span class="value" style="color: var(--fg); font-weight: bold;">"harukun@zli.uoa"</span>
                </div>
                <div class="info-item" style="border: none; margin-bottom: 5px;">
                     <span class="value">"-----------"</span>
                </div>

                <div class="info-item">
                    <span class="key">"OS"</span>
                    <span class="value">"Japanese man 22.0"</span>
                </div>
                <div class="info-item">
                    <span class="key">"Host"</span>
                    <span class="value">"Aizuwakamatsu"</span>
                </div>
                <div class="info-item">
                    <span class="key">"Affiliation"</span>
                    <span class="value">
                        <a
                            href="https://zli.works/"
                            target="_blank"
                            rel="noopener noreferrer"
                            class="profile-inline-link"
                        >
                            "Zli"
                        </a>
                        " at UoA"
                    </span>
                </div>
                <div class="info-item info-item-struct">
                    <span class="key">"Favorite"</span>
                    <div class="value favorite-struct">
                        <div class="struct-header">
                            <span class="struct-type">"Favorite"</span>
                            <span class="struct-brace">" {"</span>
                        </div>
                        <div class="struct-fields">
                            {favorites.into_iter().map(|entry| {
                                let style = format!("--fav-accent: {};", entry.accent);
                                view! {
                                    <div class="struct-field" style=style>
                                        <span class="struct-key">{entry.field}</span>
                                        <span class="struct-colon">":"</span>
                                        {entry.icon}
                                        <span class="struct-field-name">
                                            {entry.name}
                                            <span class="struct-comma">","</span>
                                        </span>
                                    </div>
                                }
                            }).collect_view()}
                        </div>
                        <span class="struct-brace">"}"</span>
                    </div>
                </div>
            </div>
        </div>
    }
}

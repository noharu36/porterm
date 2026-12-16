use std::time::Duration;

use js_sys::{Function, Promise, Reflect};
use leptos::*;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;

use super::about_section::AboutSection;
use super::blog::{fetch_article_list, get_slug_from_path, Blog};
use super::github::{fetch_events, GithubActivity};
use super::music_section::{fetch_weekly_music, MusicSection};
use super::skills_section::SkillsSection;
use super::you_section::{register_or_fetch_visit, YouSection};

const DRAW_SPEED: f32 = 1.4;

fn scale_ms(ms: u32) -> u32 {
    ((ms as f32) / DRAW_SPEED).round() as u32
}

#[derive(Clone, Copy)]
struct StrokeDef {
    clip_x: f32,
    clip_y: f32,
    clip_w: f32,
    clip_h: f32,
    path_d: &'static str,
    stroke_width: f32,
    delay_ms: u32,
    duration_ms: u32,
}

#[derive(Clone, Copy)]
struct CharDef {
    ch: &'static str,
    x_offset: f32,
    hover_color: &'static str,
    title_prefix: &'static str,
    title_highlight: &'static str,
    title_suffix: &'static str,
    subtitle: &'static str,
    summary: &'static str,
    strokes: &'static [StrokeDef],
}

const H_STROKES: &[StrokeDef] = &[
    StrokeDef {
        clip_x: -6.0,
        clip_y: -10.0,
        clip_w: 80.0,
        clip_h: 210.0,
        path_d: "M 36 -43 L 36 188",
        stroke_width: 86.0,
        delay_ms: 0,
        duration_ms: 240,
    },
    StrokeDef {
        clip_x: 74.0,
        clip_y: 72.0,
        clip_w: 16.0,
        clip_h: 44.0,
        path_d: "M 49 94 L 105 94",
        stroke_width: 48.0,
        delay_ms: 140,
        duration_ms: 120,
    },
    StrokeDef {
        clip_x: 90.0,
        clip_y: -10.0,
        clip_w: 82.0,
        clip_h: 210.0,
        path_d: "M 127 -43 L 127 188",
        stroke_width: 86.0,
        delay_ms: 220,
        duration_ms: 240,
    },
];

const A_STROKES: &[StrokeDef] = &[
    StrokeDef {
        clip_x: -10.0,
        clip_y: -10.0,
        clip_w: 91.0,
        clip_h: 210.0,
        path_d: "M 56 -47 L 28 188",
        stroke_width: 96.0,
        delay_ms: 420,
        duration_ms: 240,
    },
    StrokeDef {
        clip_x: 81.0,
        clip_y: -10.0,
        clip_w: 95.0,
        clip_h: 210.0,
        path_d: "M 107 -47 L 135 188",
        stroke_width: 96.0,
        delay_ms: 600,
        duration_ms: 240,
    },
];

const R_STROKES: &[StrokeDef] = &[
    StrokeDef {
        clip_x: -10.0,
        clip_y: -10.0,
        clip_w: 91.0,
        clip_h: 210.0,
        path_d: "M 36 -43 L 36 188",
        stroke_width: 86.0,
        delay_ms: 800,
        duration_ms: 240,
    },
    StrokeDef {
        clip_x: 81.0,
        clip_y: -10.0,
        clip_w: 95.0,
        clip_h: 104.0,
        path_d: "M 45 28 L 136 28 Q 148 56 105 94",
        stroke_width: 72.0,
        delay_ms: 980,
        duration_ms: 260,
    },
    StrokeDef {
        clip_x: 81.0,
        clip_y: 94.0,
        clip_w: 95.0,
        clip_h: 106.0,
        path_d: "M 105 47 Q 138 115 135 190",
        stroke_width: 94.0,
        delay_ms: 1180,
        duration_ms: 240,
    },
];

const U1_STROKES: &[StrokeDef] = &[
    StrokeDef {
        clip_x: -10.0,
        clip_y: -10.0,
        clip_w: 91.0,
        clip_h: 210.0,
        path_d: "M 36 -43 L 36 188",
        stroke_width: 86.0,
        delay_ms: 1380,
        duration_ms: 240,
    },
    StrokeDef {
        clip_x: 81.0,
        clip_y: -10.0,
        clip_w: 95.0,
        clip_h: 210.0,
        path_d: "M 127 228 L 127 -2",
        stroke_width: 86.0,
        delay_ms: 1580,
        duration_ms: 240,
    },
];

const K_STROKES: &[StrokeDef] = &[
    StrokeDef {
        clip_x: -10.0,
        clip_y: -10.0,
        clip_w: 91.0,
        clip_h: 210.0,
        path_d: "M 36 -43 L 36 188",
        stroke_width: 86.0,
        delay_ms: 1780,
        duration_ms: 240,
    },
    StrokeDef {
        clip_x: 81.0,
        clip_y: -10.0,
        clip_w: 95.0,
        clip_h: 104.0,
        path_d: "M 162 -58 L 102 94",
        stroke_width: 120.0,
        delay_ms: 1960,
        duration_ms: 220,
    },
    StrokeDef {
        clip_x: 81.0,
        clip_y: 94.0,
        clip_w: 95.0,
        clip_h: 106.0,
        path_d: "M 102 34 L 145 195",
        stroke_width: 120.0,
        delay_ms: 2140,
        duration_ms: 220,
    },
];

const U2_STROKES: &[StrokeDef] = &[
    StrokeDef {
        clip_x: -10.0,
        clip_y: -10.0,
        clip_w: 91.0,
        clip_h: 210.0,
        path_d: "M 36 -43 L 36 188",
        stroke_width: 86.0,
        delay_ms: 2320,
        duration_ms: 240,
    },
    StrokeDef {
        clip_x: 81.0,
        clip_y: -10.0,
        clip_w: 95.0,
        clip_h: 210.0,
        path_d: "M 127 228 L 127 -2",
        stroke_width: 86.0,
        delay_ms: 2520,
        duration_ms: 240,
    },
];

const N_STROKES: &[StrokeDef] = &[
    StrokeDef {
        clip_x: -10.0,
        clip_y: -10.0,
        clip_w: 91.0,
        clip_h: 210.0,
        path_d: "M 36 -43 L 36 188",
        stroke_width: 86.0,
        delay_ms: 2720,
        duration_ms: 240,
    },
    StrokeDef {
        clip_x: 81.0,
        clip_y: -10.0,
        clip_w: 95.0,
        clip_h: 210.0,
        path_d: "M 127 -43 L 127 188",
        stroke_width: 86.0,
        delay_ms: 2900,
        duration_ms: 240,
    },
];

const HARUKUN_CHARS: &[CharDef] = &[
    CharDef {
        ch: "H",
        x_offset: 24.0,
        hover_color: "var(--red)",
        title_prefix: "",
        title_highlight: "H",
        title_suffix: "i, There.",
        subtitle: "Welcome / Site Introduction",
        summary: "このサイトはharukunのホームページです。harukunについてはAを。",
        strokes: H_STROKES,
    },
    CharDef {
        ch: "A",
        x_offset: 206.0,
        hover_color: "var(--orange)",
        title_prefix: "",
        title_highlight: "A",
        title_suffix: "bout Me.",
        subtitle: "Profile & Contact",
        summary: "自己紹介および各種連絡先・SNS リンク（既存サイトの about / contact 相当）を掲載予定。",
        strokes: A_STROKES,
    },
    CharDef {
        ch: "R",
        x_offset: 388.0,
        hover_color: "var(--yellow)",
        title_prefix: "",
        title_highlight: "R",
        title_suffix: "ecent Events.",
        subtitle: "GitHub Activity",
        summary: "GitHub での最近のコミットやイベント履歴（既存サイトの github 相当）を表示予定。",
        strokes: R_STROKES,
    },
    CharDef {
        ch: "U",
        x_offset: 570.0,
        hover_color: "var(--green)",
        title_prefix: "m",
        title_highlight: "U",
        title_suffix: "sic.",
        subtitle: "Last.fm Top Tracks & Artists",
        summary: "Last.fm の user.getTopTracks / user.getTopArtists と連携し、直近 7 日間の TOP5 を表示。",
        strokes: U1_STROKES,
    },
    CharDef {
        ch: "K",
        x_offset: 752.0,
        hover_color: "var(--aqua)",
        title_prefix: "s",
        title_highlight: "K",
        title_suffix: "ills.",
        subtitle: "Tech Stack",
        summary: "得意なプログラミング言語・フレームワーク・ツールなどの技術スタックを一覧表示予定。",
        strokes: K_STROKES,
    },
    CharDef {
        ch: "U",
        x_offset: 934.0,
        hover_color: "var(--blue)",
        title_prefix: "Yo",
        title_highlight: "U",
        title_suffix: ".",
        subtitle: "Today's Visitor Counter",
        summary: "今日このサイトを訪れた順番を表示する日次ビジターカウンター。",
        strokes: U2_STROKES,
    },
    CharDef {
        ch: "N",
        x_offset: 1116.0,
        hover_color: "var(--purple)",
        title_prefix: "",
        title_highlight: "N",
        title_suffix: "ote",
        subtitle: "Articles & Blog",
        summary: "技術記事やメモ（既存サイトの blog 相当）のコンテンツを掲載予定。",
        strokes: N_STROKES,
    },
];

/// Wait for the Integrafia WOFF2 webfont to finish loading before starting CSS animations.
fn wait_for_integrafia_font(on_ready: impl Fn() + 'static) {
    let doc = document();
    if let Ok(fonts) = Reflect::get(&doc, &JsValue::from_str("fonts")) {
        if let Ok(load_val) = Reflect::get(&fonts, &JsValue::from_str("load")) {
            if let Ok(load_fn) = load_val.dyn_into::<Function>() {
                if let Ok(promise_val) =
                    load_fn.call1(&fonts, &JsValue::from_str("200px Integrafia"))
                {
                    if let Ok(promise) = promise_val.dyn_into::<Promise>() {
                        let cb = Closure::once(move |_: JsValue| {
                            on_ready();
                        });
                        let _ = promise.then(&cb);
                        cb.forget();
                        return;
                    }
                }
            }
        }
    }
    on_ready();
}

#[component]
pub fn Portfolio() -> impl IntoView {
    let has_initial_article = get_slug_from_path().is_some();
    let (font_loaded, set_font_loaded) = create_signal(false);
    let (is_completed, set_is_completed) = create_signal(has_initial_article);
    let (active_page, set_active_page) =
        create_signal::<Option<usize>>(if has_initial_article { Some(6) } else { None });
    let (transition_dir, set_transition_dir) = create_signal("up");
    let (load_github, set_load_github) = create_signal(false);
    let (load_music, set_load_music) = create_signal(false);
    let (load_blog, set_load_blog) = create_signal(has_initial_article);

    let github_events = create_resource(
        move || load_github.get(),
        |should_load| async move {
            if !should_load {
                None
            } else {
                Some(fetch_events().await)
            }
        },
    );

    let blog_articles = create_resource(
        move || load_blog.get(),
        |should_load| async move {
            if !should_load {
                None
            } else {
                Some(fetch_article_list().await)
            }
        },
    );

    let music_tracks = create_resource(
        move || load_music.get(),
        |should_load| async move {
            if !should_load {
                None
            } else {
                Some(fetch_weekly_music().await)
            }
        },
    );

    let visit_resource = create_resource(|| (), |_| register_or_fetch_visit());

    create_effect(move |_| {
        wait_for_integrafia_font(move || {
            set_font_loaded.set(true);
        });
    });

    // Guarantee completion state even if SVG mask animationend is skipped by a browser.
    create_effect(move |_| {
        if !font_loaded.get() {
            return;
        }
        let total_ms = HARUKUN_CHARS
            .iter()
            .flat_map(|c| c.strokes.iter())
            .map(|s| scale_ms(s.delay_ms) + scale_ms(s.duration_ms))
            .max()
            .unwrap_or(0)
            + 20;
        set_timeout(
            move || {
                set_is_completed.set(true);
            },
            Duration::from_millis(total_ms as u64),
        );
    });

    let navigate_to = move |target_idx: usize| {
        if target_idx == 2 {
            set_load_github.set(true);
        } else if target_idx == 3 {
            set_load_music.set(true);
        } else if target_idx == 6 {
            set_load_blog.set(true);
        }
        let current = active_page.get_untracked();
        let dir = match current {
            None => "up",
            Some(prev) if target_idx > prev => "right",
            Some(prev) if target_idx < prev => "left",
            _ => return,
        };
        set_transition_dir.set(dir);
        set_active_page.set(Some(target_idx));
    };

    let back_home = move |_| {
        set_active_page.set(None);
    };

    let last_char_idx = HARUKUN_CHARS.len() - 1;

    view! {
        <main class="integrafia-demo">
            <section class="integrafia-stage-wrapper">
                <div class="integrafia-viewport">
                    <div
                        class="harukun-home-view"
                        class:is-hidden=move || active_page.get().is_some()
                    >
                        <div
                            class="harukun-stage"
                            class:is-playing=move || font_loaded.get()
                            class:is-completed=move || is_completed.get()
                        >
                            <svg
                                class="harukun-svg"
                                viewBox="0 0 1356 232"
                                role="img"
                                aria-label="HARUKUN"
                            >
                                <defs>
                                    {HARUKUN_CHARS.iter().enumerate().map(|(ci, cdef)| {
                                        let mask_id = format!("mask-char-{ci}");
                                        let last_stroke_idx = cdef.strokes.len() - 1;
                                        view! {
                                            <>
                                                {cdef.strokes.iter().enumerate().map(|(si, st)| {
                                                    let clip_id = format!("clip-char-{ci}-{si}");
                                                    view! {
                                                        <clipPath id=clip_id clipPathUnits="userSpaceOnUse">
                                                            <rect
                                                                x=st.clip_x
                                                                y=st.clip_y
                                                                width=st.clip_w
                                                                height=st.clip_h
                                                            />
                                                        </clipPath>
                                                    }
                                                }).collect_view()}

                                                <mask
                                                    id=mask_id
                                                    maskUnits="userSpaceOnUse"
                                                    maskContentUnits="userSpaceOnUse"
                                                    x="-20"
                                                    y="-20"
                                                    width="220"
                                                    height="240"
                                                >
                                                    {cdef.strokes.iter().enumerate().map(|(si, st)| {
                                                        let clip_url = format!("url(#clip-char-{ci}-{si})");
                                                        let style = format!(
                                                            "--delay: {}ms; --duration: {}ms;",
                                                            scale_ms(st.delay_ms),
                                                            scale_ms(st.duration_ms)
                                                        );
                                                        let is_final_stroke = ci == last_char_idx && si == last_stroke_idx;
                                                        view! {
                                                            <g clip-path=clip_url>
                                                                <path
                                                                    class="harukun-mask-stroke"
                                                                    d=st.path_d
                                                                    stroke="#ffffff"
                                                                    stroke-width=st.stroke_width
                                                                    stroke-linecap="round"
                                                                    stroke-linejoin="round"
                                                                    fill="none"
                                                                    pathLength="1"
                                                                    style=style
                                                                    on:animationend=move |_| {
                                                                        if is_final_stroke {
                                                                            set_is_completed.set(true);
                                                                        }
                                                                    }
                                                                />
                                                            </g>
                                                        }
                                                    }).collect_view()}
                                                </mask>
                                            </>
                                        }
                                    }).collect_view()}
                                </defs>

                                {HARUKUN_CHARS.iter().enumerate().map(|(ci, cdef)| {
                                    let translate = format!("translate({}, 18)", cdef.x_offset);
                                    let mask_url = format!("url(#mask-char-{ci})");
                                    let char_style = format!("--hover-color: {};", cdef.hover_color);
                                    let full_title = format!("{}{}{}", cdef.title_prefix, cdef.title_highlight, cdef.title_suffix);

                                    view! {
                                        <g transform=translate>
                                            <g
                                                class="harukun-char-wrap"
                                                class:is-interactive=move || is_completed.get()
                                                style=char_style
                                                role=move || if is_completed.get() { Some("button") } else { None }
                                                tabindex=move || if is_completed.get() { Some("0") } else { None }
                                                aria-label=format!("Open {}", full_title)
                                                on:click=move |_| {
                                                    if is_completed.get() {
                                                        navigate_to(ci);
                                                    }
                                                }
                                                on:keydown=move |ev| {
                                                    if is_completed.get() && (ev.key() == "Enter" || ev.key() == " ") {
                                                        ev.prevent_default();
                                                        navigate_to(ci);
                                                    }
                                                }
                                            >
                                                <rect
                                                    class="harukun-hit"
                                                    x="-6"
                                                    y="-8"
                                                    width="175"
                                                    height="214"
                                                    fill="transparent"
                                                />

                                                <text
                                                    class="harukun-glyph"
                                                    x="0"
                                                    y="185"
                                                    font-family="'Integrafia', sans-serif"
                                                    font-size="200"
                                                    fill="currentColor"
                                                    mask=mask_url
                                                >
                                                    {cdef.ch}
                                                </text>

                                                <rect
                                                    class="harukun-underline"
                                                    x="0"
                                                    y="196"
                                                    width="163"
                                                    height="6"
                                                    rx="3"
                                                />
                                            </g>
                                        </g>
                                    }
                                }).collect_view()}

                                <rect
                                    class="harukun-cursor"
                                    class:is-visible=move || is_completed.get()
                                    x="1302"
                                    y="20"
                                    width="22"
                                    height="182"
                                    rx="4"
                                />
                            </svg>
                        </div>

                        <p class="integrafia-hint" class:is-visible=move || is_completed.get()>
                            "Select any letter to explore"
                        </p>
                    </div>

                    <div
                        class="harukun-page-view"
                        class:is-visible=move || active_page.get().is_some()
                    >
                        <nav class="harukun-mini-nav" aria-label="Section navigation">
                            <button
                                class="integrafia-btn harukun-back-btn"
                                on:click=back_home
                            >
                                "← HARUKUN"
                            </button>

                            <div class="harukun-mini-letters">
                                {HARUKUN_CHARS.iter().enumerate().map(|(ci, cdef)| {
                                    let btn_style = format!("--accent: {};", cdef.hover_color);
                                    let title = format!("{}{}{}", cdef.title_prefix, cdef.title_highlight, cdef.title_suffix);
                                    view! {
                                        <button
                                            class="harukun-mini-letter"
                                            class:is-active=move || active_page.get() == Some(ci)
                                            style=btn_style
                                            title=title
                                            on:click=move |_| navigate_to(ci)
                                        >
                                            {cdef.ch}
                                        </button>
                                    }
                                }).collect_view()}
                            </div>
                        </nav>

                        <div class="harukun-page-slot">
                            {move || {
                                active_page.get().map(|idx| {
                                    let page = &HARUKUN_CHARS[idx];
                                    let dir = transition_dir.get_untracked();
                                    let card_class = format!("harukun-page-card dir-{dir}");
                                    let card_style = format!("--accent: {};", page.hover_color);
                                    let index_badge = format!("{:02} / {}", idx + 1, page.ch);

                                    view! {
                                        <article class=card_class style=card_style>
                                            <div class="harukun-page-meta">
                                                <span class="harukun-page-index">{index_badge}</span>
                                                <span class="harukun-page-subtitle">{page.subtitle}</span>
                                            </div>

                                            <h1 class="page-integrafia-title">
                                                <span class="title-dim">{page.title_prefix}</span>
                                                <span class="title-key">{page.title_highlight}</span>
                                                <span class="title-dim">{page.title_suffix}</span>
                                            </h1>

                                            <div class="harukun-page-divider"></div>

                                            {match idx {
                                                0 => view! {
                                                    <p class="harukun-page-summary">
                                                        "このサイトはharukunのホームページです。harukunについては"
                                                        <button
                                                            type="button"
                                                            class="harukun-inline-nav"
                                                            style="--inline-accent: var(--orange);"
                                                            on:click=move |_| navigate_to(1)
                                                        >
                                                            "A"
                                                        </button>
                                                        "を。"
                                                    </p>
                                                }.into_view(),
                                                1 => view! { <AboutSection /> }.into_view(),
                                                2 => view! { <GithubActivity events_resource=github_events /> }.into_view(),
                                                3 => view! { <MusicSection music_resource=music_tracks /> }.into_view(),
                                                4 => view! { <SkillsSection /> }.into_view(),
                                                5 => view! { <YouSection visit_resource=visit_resource /> }.into_view(),
                                                6 => view! { <Blog articles_resource=blog_articles /> }.into_view(),
                                                _ => view! {
                                                    <p class="harukun-page-summary">
                                                        {page.summary}
                                                    </p>
                                                }.into_view(),
                                            }}
                                        </article>
                                    }
                                })
                            }}
                        </div>
                    </div>
                </div>
            </section>

            <footer class="integrafia-footer">
                <span>
                    "Font: "
                    <a
                        href="https://fontstruct.com/fontstructions/show/712911/integrafia"
                        target="_blank"
                        rel="noopener noreferrer"
                    >
                        "Integrafia"
                    </a>
                    " by V. Sarela (Yautja) — "
                    <a
                        href="http://creativecommons.org/licenses/by-nc-nd/3.0/"
                        target="_blank"
                        rel="noopener noreferrer"
                    >
                        "CC BY-NC-ND 3.0"
                    </a>
                </span>
            </footer>
        </main>
    }
}

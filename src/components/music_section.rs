use gloo_net::http::Request;
use leptos::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WeeklyTrack {
    pub rank: u32,
    pub name: String,
    pub artist: String,
    pub playcount: u32,
    pub url: String,
    pub artwork_url: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TopArtist {
    pub rank: u32,
    pub name: String,
    pub playcount: u32,
    pub url: String,
    pub image_url: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WeeklyMusicResponse {
    pub user: String,
    pub period: Option<String>,
    pub tracks: Vec<WeeklyTrack>,
    pub artists: Vec<TopArtist>,
}

#[derive(Deserialize)]
struct ApiErrorResponse {
    error: String,
}

fn format_playcount(count: u32) -> String {
    if count == 1 {
        "1 play".to_string()
    } else {
        format!("{count} plays")
    }
}

fn format_period_label(period: Option<&str>) -> String {
    match period {
        Some("7day") | None => "Last 7 Days".to_string(),
        Some(other) => other.to_string(),
    }
}

pub async fn fetch_weekly_music() -> Result<WeeklyMusicResponse, String> {
    let resp = Request::get("/api/music")
        .send()
        .await
        .map_err(|e| e.to_string())?;

    let content_type = resp
        .headers()
        .get("content-type")
        .unwrap_or_default()
        .to_lowercase();

    if !content_type.contains("application/json") {
        return Err(
            "Worker API (/api/music) is unavailable in static-only preview. Run with Wrangler or deploy to Cloudflare Workers."
                .to_string(),
        );
    }

    if !resp.ok() {
        if let Ok(err_body) = resp.json::<ApiErrorResponse>().await {
            return Err(err_body.error);
        }
        return Err(format!("API Error: {}", resp.status()));
    }

    resp.json::<WeeklyMusicResponse>()
        .await
        .map_err(|e| e.to_string())
}

#[component]
pub fn MusicSection(
    music_resource: Resource<bool, Option<Result<WeeklyMusicResponse, String>>>,
) -> impl IntoView {
    view! {
        <div class="harukun-music-section">
            <Suspense fallback=move || view! { <p class="music-loading">"Loading music charts..."</p> }>
                {move || {
                    music_resource.get().flatten().map(|result| match result {
                        Ok(data) => {
                            let period_label = format_period_label(data.period.as_deref());
                            let user_url = format!("https://listenbrainz.org/user/{}/", data.user);
                            let user_label = format!("@{user}", user = data.user);

                            view! {
                                <div class="music-header">
                                    <span class="music-period">{period_label}</span>
                                    <a
                                        class="music-profile-link"
                                        href=user_url
                                        target="_blank"
                                        rel="noopener noreferrer"
                                    >
                                        {format!("ListenBrainz {}", user_label)}
                                    </a>
                                </div>

                                <div class="music-columns">
                                    <div class="music-column">
                                        <h2 class="harukun-section-heading">"Top Tracks"</h2>
                                        {if data.tracks.is_empty() {
                                            view! {
                                                <p class="music-empty">"No tracks played in the last 7 days."</p>
                                            }.into_view()
                                        } else {
                                            view! {
                                                <ol class="music-track-list">
                                                    {data.tracks.into_iter().map(|track| {
                                                        let rank_str = format!("{:02}", track.rank);
                                                        let is_top = track.rank == 1;
                                                        let play_label = format_playcount(track.playcount);
                                                        let art_alt = format!("{} — {} artwork", track.artist, track.name);

                                                        view! {
                                                            <li>
                                                                <a
                                                                    class="music-track-card"
                                                                    class:is-top=is_top
                                                                    href=track.url
                                                                    target="_blank"
                                                                    rel="noopener noreferrer"
                                                                >
                                                                    <span class="music-rank">{rank_str}</span>

                                                                    {match track.artwork_url {
                                                                        Some(src) => view! {
                                                                            <img
                                                                                class="music-artwork"
                                                                                src=src
                                                                                alt=art_alt
                                                                            />
                                                                        }.into_view(),
                                                                        None => view! {
                                                                            <div class="music-artwork-fallback" aria-hidden="true">
                                                                                <svg viewBox="0 0 24 24">
                                                                                    <circle cx="12" cy="12" r="9" fill="none" stroke="currentColor" stroke-width="1.6" />
                                                                                    <circle cx="12" cy="12" r="2.5" fill="currentColor" />
                                                                                </svg>
                                                                            </div>
                                                                        }.into_view(),
                                                                    }}

                                                                    <div class="music-track-meta">
                                                                        <span class="music-track-name">{track.name}</span>
                                                                        <span class="music-track-artist">{track.artist}</span>
                                                                    </div>

                                                                    <span class="music-playcount">{play_label}</span>
                                                                </a>
                                                            </li>
                                                        }
                                                    }).collect_view()}
                                                </ol>
                                            }.into_view()
                                        }}
                                    </div>

                                    <div class="music-column">
                                        <h2 class="harukun-section-heading">"Top Artists"</h2>
                                        {if data.artists.is_empty() {
                                            view! {
                                                <p class="music-empty">"No artists played in the last 7 days."</p>
                                            }.into_view()
                                        } else {
                                            view! {
                                                <ol class="music-track-list">
                                                    {data.artists.into_iter().map(|artist| {
                                                        let rank_str = format!("{:02}", artist.rank);
                                                        let is_top = artist.rank == 1;
                                                        let play_label = format_playcount(artist.playcount);
                                                        let img_alt = format!("{} photo", artist.name);

                                                        view! {
                                                            <li>
                                                                <a
                                                                    class="music-track-card"
                                                                    class:is-top=is_top
                                                                    href=artist.url
                                                                    target="_blank"
                                                                    rel="noopener noreferrer"
                                                                >
                                                                    <span class="music-rank">{rank_str}</span>

                                                                    {match artist.image_url {
                                                                        Some(src) => view! {
                                                                            <img
                                                                                class="music-artist-avatar"
                                                                                src=src
                                                                                alt=img_alt
                                                                            />
                                                                        }.into_view(),
                                                                        None => view! {
                                                                            <div class="music-artist-fallback" aria-hidden="true">
                                                                                <svg viewBox="0 0 24 24">
                                                                                    <circle cx="12" cy="8.5" r="3.5" fill="none" stroke="currentColor" stroke-width="1.6" />
                                                                                    <path d="M5.5 19.5c.8-3.2 3.3-5 6.5-5s5.7 1.8 6.5 5" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" />
                                                                                </svg>
                                                                            </div>
                                                                        }.into_view(),
                                                                    }}

                                                                    <div class="music-track-meta">
                                                                        <span class="music-track-name">{artist.name}</span>
                                                                    </div>

                                                                    <span class="music-playcount">{play_label}</span>
                                                                </a>
                                                            </li>
                                                        }
                                                    }).collect_view()}
                                                </ol>
                                            }.into_view()
                                        }}
                                    </div>
                                </div>
                            }.into_view()
                        }
                        Err(e) => view! {
                            <div class="music-error-box">
                                <p class="music-error">{e}</p>
                            </div>
                        }.into_view(),
                    })
                }}
            </Suspense>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_top_tracks_and_artists_payload() {
        let json = r#"{
            "user": "noharu0306",
            "period": "7day",
            "tracks": [
                {
                    "rank": 1,
                    "name": "Insomnia",
                    "artist": "清水 翔太",
                    "playcount": 1,
                    "url": "https://listenbrainz.org/release/348fafec-5cd2-4f36-86a7-cdbe9de87597/",
                    "artwork_url": "https://example.com/cover.jpg"
                }
            ],
            "artists": [
                {
                    "rank": 1,
                    "name": "清水 翔太",
                    "playcount": 1,
                    "url": "https://listenbrainz.org/artist/9262c0e1-c37e-4b87-896f-f394e70515fa/",
                    "image_url": null
                }
            ]
        }"#;

        let parsed: WeeklyMusicResponse = serde_json::from_str(json).unwrap();
        assert_eq!(parsed.user, "noharu0306");
        assert_eq!(parsed.tracks.len(), 1);
        assert_eq!(parsed.artists.len(), 1);
        assert_eq!(parsed.artists[0].image_url, None);
        assert_eq!(format_playcount(parsed.tracks[0].playcount), "1 play");
        assert_eq!(format_playcount(5), "5 plays");
        assert_eq!(format_period_label(parsed.period.as_deref()), "Last 7 Days");
    }
}

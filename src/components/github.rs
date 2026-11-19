use chrono::{DateTime, Duration, Local, NaiveDate, TimeZone, Utc};
use gloo_net::http::Request;
use leptos::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Actor {
    pub display_login: String,
    pub avatar_url: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Repo {
    pub name: String,
    pub url: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GithubEvent {
    pub id: String,
    #[serde(rename = "type")]
    pub event_type: String,
    pub actor: Actor,
    pub repo: Repo,
    pub created_at: DateTime<Utc>,
}

#[derive(Clone, Debug, PartialEq)]
struct ChartPoint {
    date: NaiveDate,
    count: i32,
    x: f32,
    y: f32,
}

#[derive(Clone, Debug, PartialEq)]
struct ActivityChart {
    max_events: i32,
    points: Vec<ChartPoint>,
    total_events: i32,
}

const CHART_LEFT: f32 = 40.0;
const CHART_RIGHT: f32 = 582.0;
const CHART_TOP: f32 = 20.0;
const CHART_BOTTOM: f32 = 130.0;
const CHART_DAYS: i64 = 30;

/// Aggregate events over the trailing 30 days (inclusive of `today`) in the given timezone.
fn aggregate_daily_counts<Tz: TimeZone>(
    events: &[GithubEvent],
    today: NaiveDate,
    tz: &Tz,
) -> HashMap<NaiveDate, i32> {
    let start_date = today - Duration::days(CHART_DAYS - 1);
    let mut daily_counts = HashMap::new();

    for event in events {
        let date = event.created_at.with_timezone(tz).date_naive();
        if date >= start_date && date <= today {
            *daily_counts.entry(date).or_insert(0) += 1;
        }
    }

    daily_counts
}

/// Build SVG chart geometry aligned to the grid (`Y=20..130`, `X=40..582`).
/// `max_events` is rounded up to an even integer (>= 4) so `0`, `max/2`, and `max`
/// align cleanly with the three horizontal grid lines (`130`, `75`, `20`).
fn build_activity_chart<Tz: TimeZone>(
    events: &[GithubEvent],
    today: NaiveDate,
    tz: &Tz,
) -> ActivityChart {
    let start_date = today - Duration::days(CHART_DAYS - 1);
    let daily_counts = aggregate_daily_counts(events, today, tz);

    let raw_max = daily_counts.values().max().copied().unwrap_or(0).max(4);
    let max_events = if raw_max % 2 == 0 {
        raw_max
    } else {
        raw_max + 1
    };

    let width = CHART_RIGHT - CHART_LEFT;
    let height = CHART_BOTTOM - CHART_TOP;
    let height_scale = height / (max_events as f32);

    let mut points = Vec::with_capacity(CHART_DAYS as usize);
    for i in 0..CHART_DAYS {
        let date = start_date + Duration::days(i);
        let count = *daily_counts.get(&date).unwrap_or(&0);
        let x = CHART_LEFT + (i as f32 * (width / (CHART_DAYS - 1) as f32));
        let y = CHART_BOTTOM - (count as f32 * height_scale);
        points.push(ChartPoint { date, count, x, y });
    }

    let total_events = daily_counts.values().sum();
    ActivityChart {
        max_events,
        points,
        total_events,
    }
}

pub async fn fetch_events() -> Result<Vec<GithubEvent>, String> {
    let url = "https://api.github.com/users/noharu36/events/public?per_page=100";
    let resp = Request::get(url).send().await.map_err(|e| e.to_string())?;

    if !resp.ok() {
        return Err(format!("API Error: {}", resp.status()));
    }

    let events: Vec<GithubEvent> = resp.json().await.map_err(|e| e.to_string())?;
    Ok(events)
}

#[component]
pub fn GithubActivity(
    events_resource: Resource<bool, Option<Result<Vec<GithubEvent>, String>>>,
) -> impl IntoView {
    view! {
        <div class="github-activity">
            <Suspense fallback=move || view! { <p class="github-loading">"Loading activity..."</p> }>
                {move || {
                    events_resource.get().flatten().map(|result| match result {
                        Ok(events) => {
                            let today = Local::now().date_naive();
                            let chart = build_activity_chart(&events, today, &Local);

                            let points_str = chart
                                .points
                                .iter()
                                .map(|p| format!("{:.2},{:.2}", p.x, p.y))
                                .collect::<Vec<_>>()
                                .join(" ");

                            let circles_view = chart
                                .points
                                .iter()
                                .filter(|p| p.count > 0)
                                .map(|p| {
                                    let unit = if p.count == 1 { "event" } else { "events" };
                                    let tooltip = format!("{}: {} {}", p.date.format("%Y-%m-%d"), p.count, unit);
                                    view! {
                                        <circle cx=p.x cy=p.y r="4" fill="var(--bg0)" stroke="var(--yellow)" stroke-width="2">
                                            <title>{tooltip}</title>
                                        </circle>
                                    }
                                })
                                .collect_view();

                            let x_labels_view = chart
                                .points
                                .iter()
                                .enumerate()
                                .filter(|(i, _)| i % 5 == 0 || *i == (CHART_DAYS as usize - 1))
                                .map(|(_, p)| {
                                    view! {
                                        <text x=p.x y="146" text-anchor="middle" class="chart-label">
                                            {p.date.format("%m/%d").to_string()}
                                        </text>
                                    }
                                })
                                .collect_view();

                            let mid_label = (chart.max_events / 2).to_string();
                            let max_label = chart.max_events.to_string();

                            view! {
                                <div class="chart-container">
                                    <div class="chart-header">
                                        <h2 class="harukun-section-heading">"Activity (Last 30 Days)"</h2>
                                        <span class="chart-total">
                                            {format!("Total: {} events", chart.total_events)}
                                        </span>
                                    </div>

                                    <svg width="100%" height="155" viewBox="0 0 600 155" class="github-chart-svg">
                                        <line x1="40" y1="20" x2="582" y2="20" stroke="var(--bg2)" stroke-dasharray="4" />
                                        <line x1="40" y1="75" x2="582" y2="75" stroke="var(--bg2)" stroke-dasharray="4" />
                                        <line x1="40" y1="130" x2="582" y2="130" stroke="var(--fg4)" />
                                        <line x1="40" y1="15" x2="40" y2="130" stroke="var(--fg4)" />

                                        <polyline
                                            points=points_str
                                            fill="none"
                                            stroke="var(--orange)"
                                            stroke-width="2"
                                            stroke-linejoin="round"
                                        />

                                        {circles_view}
                                        {x_labels_view}

                                        <text x="33" y="133" text-anchor="end" class="chart-label">"0"</text>
                                        <text x="33" y="78" text-anchor="end" class="chart-label">{mid_label}</text>
                                        <text x="33" y="23" text-anchor="end" class="chart-label">{max_label}</text>
                                    </svg>
                                </div>

                                <div class="events-section">
                                    <h2 class="harukun-section-heading">"Recent Events"</h2>
                                    {if events.is_empty() {
                                        view! { <p class="github-empty">"No recent public events."</p> }.into_view()
                                    } else {
                                        view! {
                                            <ul class="event-list">
                                                {events.into_iter().take(10).map(|event| {
                                                    let repo_url = format!("https://github.com/{}", event.repo.name);
                                                    let local_time = event.created_at.with_timezone(&Local).format("%m-%d %H:%M").to_string();
                                                    view! {
                                                        <li class="event-item">
                                                            <span class="event-time">{local_time}</span>
                                                            <span class="event-type" style="color: var(--purple)">
                                                                {format!("[{}] ", event.event_type.replace("Event", ""))}
                                                            </span>
                                                            <a
                                                                href=repo_url
                                                                target="_blank"
                                                                rel="noopener noreferrer"
                                                                class="event-repo"
                                                                style="color: var(--blue)"
                                                            >
                                                                {event.repo.name}
                                                            </a>
                                                        </li>
                                                    }
                                                }).collect_view()}
                                            </ul>
                                        }.into_view()
                                    }}
                                </div>
                            }.into_view()
                        }
                        Err(e) => view! { <p class="error">{format!("Error: {}", e)}</p> }.into_view(),
                    })
                }}
            </Suspense>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::FixedOffset;

    fn make_event(id: &str, rfc3339: &str) -> GithubEvent {
        GithubEvent {
            id: id.to_string(),
            event_type: "PushEvent".to_string(),
            actor: Actor {
                display_login: "noharu36".to_string(),
                avatar_url: String::new(),
            },
            repo: Repo {
                name: "noharu36/porterm".to_string(),
                url: "https://api.github.com/repos/noharu36/porterm".to_string(),
            },
            created_at: DateTime::parse_from_rfc3339(rfc3339)
                .unwrap()
                .with_timezone(&Utc),
        }
    }

    #[test]
    fn chart_aligns_scale_and_boundaries_correctly() {
        let jst = FixedOffset::east_opt(9 * 3600).unwrap();
        let today = NaiveDate::from_ymd_opt(2026, 11, 18).unwrap();

        let events = vec![
            // Today in JST (2026-11-18 00:30 JST = 2026-11-17 15:30 UTC) -> should count on today!
            make_event("1", "2026-11-17T15:30:00Z"),
            make_event("2", "2026-11-18T02:00:00Z"),
            make_event("3", "2026-11-18T03:00:00Z"),
            make_event("4", "2026-11-18T04:00:00Z"),
            make_event("5", "2026-11-18T05:00:00Z"), // 5 events today -> rounds up to even 6
            // Exactly 29 days ago (start_date = 2026-10-20) -> included
            make_event("6", "2026-10-20T00:00:00+09:00"),
            // 30 days ago (2026-10-19) -> excluded
            make_event("7", "2026-10-19T23:59:59+09:00"),
        ];

        let chart = build_activity_chart(&events, today, &jst);

        assert_eq!(chart.points.len(), 30);
        assert_eq!(chart.max_events, 6);
        assert_eq!(chart.total_events, 6);

        // First day (2026-10-20)
        assert_eq!(chart.points[0].date, NaiveDate::from_ymd_opt(2026, 10, 20).unwrap());
        assert_eq!(chart.points[0].count, 1);
        assert!((chart.points[0].x - CHART_LEFT).abs() < 0.01);

        // Zero count day aligns to bottom grid line (130.0)
        assert_eq!(chart.points[1].count, 0);
        assert!((chart.points[1].y - CHART_BOTTOM).abs() < 0.01);

        // Last day (today = 2026-11-18) aligns cleanly within CHART_RIGHT (582.0)
        let last = chart.points.last().unwrap();
        assert_eq!(last.date, today);
        assert_eq!(last.count, 5);
        assert!((last.x - CHART_RIGHT).abs() < 0.01);

        // Mid count (3 out of 6) would map to exact middle grid line (75.0)
        let mid_events = vec![
            make_event("m1", "2026-11-18T01:00:00+09:00"),
            make_event("m2", "2026-11-18T02:00:00+09:00"),
            make_event("m3", "2026-11-18T03:00:00+09:00"),
        ];
        let mid_chart = build_activity_chart(&mid_events, today, &jst);
        assert_eq!(mid_chart.max_events, 4);
        assert!((mid_chart.points.last().unwrap().y - (CHART_BOTTOM - (3.0 / 4.0) * 110.0)).abs() < 0.01);
    }
}

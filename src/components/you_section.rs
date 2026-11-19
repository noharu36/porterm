use gloo_net::http::Request;
use js_sys::{Function, Reflect};
use leptos::*;
use serde::{Deserialize, Serialize};
use wasm_bindgen::{JsCast, JsValue};

const VISIT_STORAGE_KEY: &str = "porterm_daily_visit_v1";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct VisitStatus {
    pub date: String,
    pub visitor_number: u64,
    pub total: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct StoredVisit {
    date: String,
    visitor_number: u64,
}

#[derive(Deserialize)]
struct VisitGetResponse {
    date: String,
    total: u64,
}

#[derive(Deserialize)]
struct VisitPostResponse {
    date: String,
    visitor_number: u64,
    total: u64,
}

#[derive(Deserialize)]
struct ApiErrorResponse {
    error: String,
}

fn ordinal_suffix(n: u64) -> &'static str {
    let mod100 = n % 100;
    if (11..=13).contains(&mod100) {
        return "th";
    }
    match n % 10 {
        1 => "st",
        2 => "nd",
        3 => "rd",
        _ => "th",
    }
}

fn get_stored_visit() -> Option<StoredVisit> {
    let storage = Reflect::get(&window(), &JsValue::from_str("localStorage")).ok()?;
    if storage.is_null() || storage.is_undefined() {
        return None;
    }
    let get_item = Reflect::get(&storage, &JsValue::from_str("getItem"))
        .ok()?
        .dyn_into::<Function>()
        .ok()?;
    let raw = get_item
        .call1(&storage, &JsValue::from_str(VISIT_STORAGE_KEY))
        .ok()?
        .as_string()?;
    serde_json::from_str::<StoredVisit>(&raw).ok()
}

fn save_stored_visit(visit: &StoredVisit) {
    let Ok(storage) = Reflect::get(&window(), &JsValue::from_str("localStorage")) else {
        return;
    };
    if storage.is_null() || storage.is_undefined() {
        return;
    }
    let Ok(set_item_val) = Reflect::get(&storage, &JsValue::from_str("setItem")) else {
        return;
    };
    let Ok(set_item) = set_item_val.dyn_into::<Function>() else {
        return;
    };
    if let Ok(json) = serde_json::to_string(visit) {
        let _ = set_item.call2(
            &storage,
            &JsValue::from_str(VISIT_STORAGE_KEY),
            &JsValue::from_str(&json),
        );
    }
}

async fn parse_json_response<T: serde::de::DeserializeOwned>(
    resp: gloo_net::http::Response,
) -> Result<T, String> {
    let content_type = resp
        .headers()
        .get("content-type")
        .unwrap_or_default()
        .to_lowercase();

    if !content_type.contains("application/json") {
        return Err(
            "Worker API (/api/visit) is unavailable in static-only preview. Run with Wrangler or deploy to Cloudflare Workers."
                .to_string(),
        );
    }

    if !resp.ok() {
        if let Ok(err_body) = resp.json::<ApiErrorResponse>().await {
            return Err(err_body.error);
        }
        return Err(format!("API Error: {}", resp.status()));
    }

    resp.json::<T>().await.map_err(|e| e.to_string())
}

async fn post_new_visit() -> Result<VisitStatus, String> {
    let resp = Request::post("/api/visit")
        .send()
        .await
        .map_err(|e| e.to_string())?;
    let body: VisitPostResponse = parse_json_response(resp).await?;
    save_stored_visit(&StoredVisit {
        date: body.date.clone(),
        visitor_number: body.visitor_number,
    });
    Ok(VisitStatus {
        date: body.date,
        visitor_number: body.visitor_number,
        total: body.total,
    })
}

pub async fn register_or_fetch_visit() -> Result<VisitStatus, String> {
    if let Some(saved) = get_stored_visit() {
        let resp = Request::get("/api/visit")
            .send()
            .await
            .map_err(|e| e.to_string())?;
        let current: VisitGetResponse = parse_json_response(resp).await?;

        if current.date == saved.date && current.total >= saved.visitor_number {
            return Ok(VisitStatus {
                date: current.date,
                visitor_number: saved.visitor_number,
                total: current.total,
            });
        }
    }

    post_new_visit().await
}

#[component]
pub fn YouSection(visit_resource: Resource<(), Result<VisitStatus, String>>) -> impl IntoView {
    view! {
        <div class="harukun-you-section">
            <Suspense fallback=move || view! { <p class="you-loading">"Checking today's visitor count..."</p> }>
                {move || {
                    visit_resource.get().map(|result| match result {
                        Ok(status) => {
                            let number_str = status.visitor_number.to_string();
                            let suffix = ordinal_suffix(status.visitor_number);
                            let date_label = format!("{} JST", status.date);
                            let total_label = format!("Total visitors today: {}", status.total);
                            let jp_message = format!(
                                "あなたは今日 {} 人目の訪問者です。",
                                status.visitor_number
                            );

                            view! {
                                <div class="you-counter-card">
                                    <div class="you-counter-top">
                                        <span class="harukun-section-heading">"TODAY'S VISITOR"</span>
                                        <span class="you-date-badge">{date_label}</span>
                                    </div>

                                    <div class="you-number-row">
                                        <span class="you-number-integrafia">{number_str}</span>
                                        <span class="you-ordinal">{suffix}</span>
                                    </div>

                                    <p class="you-message">{jp_message}</p>

                                    <div class="you-counter-footer">
                                        <span class="you-total-pill">{total_label}</span>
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
    fn formats_ordinal_suffixes_correctly() {
        assert_eq!(ordinal_suffix(1), "st");
        assert_eq!(ordinal_suffix(2), "nd");
        assert_eq!(ordinal_suffix(3), "rd");
        assert_eq!(ordinal_suffix(4), "th");
        assert_eq!(ordinal_suffix(11), "th");
        assert_eq!(ordinal_suffix(12), "th");
        assert_eq!(ordinal_suffix(13), "th");
        assert_eq!(ordinal_suffix(21), "st");
        assert_eq!(ordinal_suffix(102), "nd");
        assert_eq!(ordinal_suffix(113), "th");
    }

    #[test]
    fn deserializes_visit_responses() {
        let post_json = r#"{"date":"2026-11-18","visitor_number":7,"total":7}"#;
        let post: VisitPostResponse = serde_json::from_str(post_json).unwrap();
        assert_eq!(post.date, "2026-11-18");
        assert_eq!(post.visitor_number, 7);
        assert_eq!(post.total, 7);

        let get_json = r#"{"date":"2026-11-18","total":15}"#;
        let get: VisitGetResponse = serde_json::from_str(get_json).unwrap();
        assert_eq!(get.total, 15);
    }
}

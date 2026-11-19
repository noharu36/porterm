use leptos::*;

pub fn rust_icon(class: &'static str) -> impl IntoView {
    view! {
        <svg class=class viewBox="0 0 24 24" aria-hidden="true">
            <circle
                cx="12"
                cy="12"
                r="9.2"
                fill="none"
                stroke="#fe8019"
                stroke-width="2.4"
                stroke-dasharray="1.7 1.91"
            />
            <circle
                cx="12"
                cy="12"
                r="7.4"
                fill="none"
                stroke="#fe8019"
                stroke-width="1.8"
            />
            <path
                fill="#fe8019"
                d="M8.4 7.8h4.5c2 0 3.2 1 3.2 2.6 0 1.2-.7 2-1.8 2.4l2 3.2h-2.3l-1.7-2.9h-1.8V16H8.4V7.8zm2.1 1.7v2h2.2c.8 0 1.3-.4 1.3-1s-.5-1-1.3-1h-2.2z"
            />
        </svg>
    }
}

pub fn nix_icon(class: &'static str) -> impl IntoView {
    view! {
        <svg class=class viewBox="-10.5 -10.5 21 21" aria-hidden="true">
            {[0, 60, 120, 180, 240, 300].into_iter().enumerate().map(|(i, deg)| {
                let fill = if i % 2 == 0 { "#83a598" } else { "#458588" };
                let tf = format!("rotate({deg})");
                view! {
                    <path
                        d="M -5.80 -2.55 L -4.70 -4.45 L -2.65 -4.45 L -5.31 -9.05 L -3.11 -9.05 L -0.45 -4.45 L 0.65 -2.55 Z"
                        fill=fill
                        transform=tf
                    />
                }
            }).collect_view()}
        </svg>
    }
}

/// Cigarette silhouette with glowing ember and rising smoke.
pub fn cigarettes_icon(class: &'static str) -> impl IntoView {
    view! {
        <svg class=class viewBox="0 0 24 24" aria-hidden="true">
            <rect x="2.5" y="14.5" width="4.5" height="3.6" rx="0.8" fill="#d79921" />
            <rect x="7.4" y="14.5" width="11.2" height="3.6" fill="#ebdbb2" />
            <rect x="19" y="14.5" width="2.4" height="3.6" rx="0.6" fill="#fb4934" />
            <path
                d="M19.8 12.6c0-1.4 1.3-1.8 1.3-3.2 0-1.1-1-1.6-1-2.8M17.2 12.2c0-1 .9-1.4.9-2.5"
                fill="none"
                stroke="#a89984"
                stroke-width="1.4"
                stroke-linecap="round"
            />
        </svg>
    }
}

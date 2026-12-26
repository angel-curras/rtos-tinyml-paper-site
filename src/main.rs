use leptos::prelude::*;

#[component]
fn App() -> impl IntoView {
    view! {
        <main>
            <h1>"Real-Time TinyML on Microcontrollers: Mechanisms, Timing Metrics, and Guarantees"</h1>
            <section>
                <h2>"Visualization"</h2>
                <Animation />
            </section>
        </main>
    }
}

#[component]
fn Animation() -> impl IntoView {
    view! {
        <svg viewBox="0 0 300 100">
            <circle cx="20" cy="50" r="10" fill="steelblue">
                <animate
                    attributeName="cx"
                    from="20"
                    to="280"
                    dur="3s"
                    repeatCount="indefinite"
                />
            </circle>
        </svg>
    }
}

fn main() {
    leptos::mount::mount_to_body(App);
}

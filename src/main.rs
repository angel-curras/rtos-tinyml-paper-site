use leptos::prelude::*;
use leptos::task::spawn_local;
use wasm_bindgen_futures::JsFuture;

const PAPER_TITLE: &str =
    "Real-Time TinyML on Microcontrollers: Mechanisms, Timing Metrics, and Guarantees";
const CONFERENCE: &str = "Graduate Seminar Course ECAISEVCML27";
const EMAIL: &str = "angel.curras@hm.edu";

const ABSTRACT: &str = "On a microcontroller, machine learning inference can run alongside other tasks with deadlines. \
    Isolated inference benchmarks do not establish whether those deadlines are met. \
    This focused review compares mechanisms for predictable timing in microcontroller systems running TinyML inference, \
    the metrics used to evaluate them, and the evidence for timing guarantees. \
    The studies examine task scheduling, preemption, core assignment and parallelism, and resource management. \
    Latency is the most frequently reported metric, and some studies report deadline misses when tasks share a processor. \
    One study provides a sufficient schedulability test under stated task-model and worst-case timing assumptions. \
    None establishes a hard deadline guarantee for the implemented system using independently justified worst-case timing bounds.";

const IEEE_QUERY: &str = r#"("Document Title":inference OR "Document Title":TinyML OR "Document Title":"neural network"
 OR "Document Title":"neural networks" OR "Document Title":"deep learning"
 OR "Document Title":DNN OR "Document Title":DNNs OR "Document Title":CNN
 OR "Document Title":CNNs OR "Document Title":"machine learning"
 OR "Abstract":inference OR "Abstract":TinyML OR "Abstract":"neural network"
 OR "Abstract":"neural networks" OR "Abstract":"deep learning"
 OR "Abstract":DNN OR "Abstract":DNNs OR "Abstract":CNN
 OR "Abstract":CNNs OR "Abstract":"machine learning")
AND ("Document Title":microcontroller OR "Document Title":microcontrollers
 OR "Document Title":MCU OR "Document Title":MCUs OR "Document Title":"Cortex-M"
 OR "Document Title":ESP32 OR "Document Title":ESP8266 OR "Document Title":STM32
 OR "Abstract":microcontroller OR "Abstract":microcontrollers
 OR "Abstract":MCU OR "Abstract":MCUs OR "Abstract":"Cortex-M"
 OR "Abstract":ESP32 OR "Abstract":ESP8266 OR "Abstract":STM32)
AND ("Document Title":scheduling OR "Document Title":preemption OR "Document Title":deadline
 OR "Document Title":deadlines OR "Document Title":schedulability OR "Document Title":WCET
 OR "Document Title":jitter OR "Document Title":"inference schedule"
 OR "Document Title":deterministic OR "Document Title":RTOS OR "Document Title":FreeRTOS
 OR "Document Title":Zephyr OR "Document Title":"timing guarantee"
 OR "Document Title":"timing guarantees" OR "Document Title":predictability
 OR "Document Title":predictable OR "Document Title":"real-time inference"
 OR "Abstract":scheduling OR "Abstract":preemption OR "Abstract":deadline
 OR "Abstract":deadlines OR "Abstract":schedulability OR "Abstract":WCET
 OR "Abstract":jitter OR "Abstract":"inference schedule"
 OR "Abstract":deterministic OR "Abstract":RTOS OR "Abstract":FreeRTOS
 OR "Abstract":Zephyr OR "Abstract":"timing guarantee"
 OR "Abstract":"timing guarantees" OR "Abstract":predictability
 OR "Abstract":predictable OR "Abstract":"real-time inference")"#;

const ACM_QUERY: &str = r#"(Title:(inference OR TinyML OR "neural network" OR "neural networks" OR "deep learning" OR DNN OR DNNs OR CNN OR CNNs OR "machine learning")
 OR Abstract:(inference OR TinyML OR "neural network" OR "neural networks" OR "deep learning" OR DNN OR DNNs OR CNN OR CNNs OR "machine learning"))
AND (Title:(microcontroller OR microcontrollers OR MCU OR MCUs OR "Cortex-M" OR ESP32 OR ESP8266 OR STM32)
 OR Abstract:(microcontroller OR microcontrollers OR MCU OR MCUs OR "Cortex-M" OR ESP32 OR ESP8266 OR STM32))
AND (Title:(scheduling OR preemption OR deadline OR deadlines OR schedulability OR WCET OR jitter OR "inference schedule" OR deterministic OR RTOS OR FreeRTOS OR Zephyr OR "timing guarantee" OR "timing guarantees" OR predictability OR predictable OR "real-time inference")
 OR Abstract:(scheduling OR preemption OR deadline OR deadlines OR schedulability OR WCET OR jitter OR "inference schedule" OR deterministic OR RTOS OR FreeRTOS OR Zephyr OR "timing guarantee" OR "timing guarantees" OR predictability OR predictable OR "real-time inference"))"#;

const ARXIV_QUERY: &str = r#"((ti:inference OR abs:inference) OR (ti:TinyML OR abs:TinyML) OR (ti:"neural network" OR abs:"neural network") OR (ti:"neural networks" OR abs:"neural networks") OR (ti:"deep learning" OR abs:"deep learning") OR (ti:DNN OR abs:DNN) OR (ti:DNNs OR abs:DNNs) OR (ti:CNN OR abs:CNN) OR (ti:CNNs OR abs:CNNs) OR (ti:"machine learning" OR abs:"machine learning")) AND ((ti:microcontroller OR abs:microcontroller) OR (ti:microcontrollers OR abs:microcontrollers) OR (ti:MCU OR abs:MCU) OR (ti:MCUs OR abs:MCUs) OR (ti:"Cortex-M" OR abs:"Cortex-M") OR (ti:ESP32 OR abs:ESP32) OR (ti:ESP8266 OR abs:ESP8266) OR (ti:STM32 OR abs:STM32)) AND ((ti:scheduling OR abs:scheduling) OR (ti:preemption OR abs:preemption) OR (ti:deadline OR abs:deadline) OR (ti:deadlines OR abs:deadlines) OR (ti:schedulability OR abs:schedulability) OR (ti:WCET OR abs:WCET) OR (ti:jitter OR abs:jitter) OR (ti:"inference schedule" OR abs:"inference schedule") OR (ti:deterministic OR abs:deterministic) OR (ti:RTOS OR abs:RTOS) OR (ti:FreeRTOS OR abs:FreeRTOS) OR (ti:Zephyr OR abs:Zephyr) OR (ti:"timing guarantee" OR abs:"timing guarantee") OR (ti:"timing guarantees" OR abs:"timing guarantees") OR (ti:predictability OR abs:predictability) OR (ti:predictable OR abs:predictable) OR (ti:"real-time inference" OR abs:"real-time inference")) AND submittedDate:[202501010000 TO 202612312359]"#;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Home,
    Queries,
    Animations,
}

fn page_from_hash(hash: &str) -> Page {
    match hash {
        "#/queries" => Page::Queries,
        "#/animations" => Page::Animations,
        _ => Page::Home,
    }
}

#[component]
fn App() -> impl IntoView {
    let page = RwSignal::new(page_from_hash(
        &window().location().hash().unwrap_or_default(),
    ));

    let listener = window_event_listener_untyped("hashchange", move |_| {
        let hash = window().location().hash().unwrap_or_default();
        page.set(page_from_hash(&hash));
        window().scroll_to_with_x_and_y(0.0, 0.0);
    });
    on_cleanup(move || listener.remove());

    Effect::new(move |_| {
        let suffix = match page.get() {
            Page::Home => "Official site",
            Page::Queries => "Search Queries",
            Page::Animations => "Animations",
        };
        document().set_title(&format!("{PAPER_TITLE} | {suffix}"));
    });

    view! {
        <header class="site-header">
            <nav aria-label="Main navigation">
                <a class="brand" href="#/">
                    <img class="brand-logo" src="/hm-logo.svg" alt="HM logo" />
                    <span>"Real-Time TinyML on Microcontrollers"</span>
                </a>
                <ul>
                    <li>
                        <a
                            href="#/queries"
                            class:active=move || page.get() == Page::Queries
                            aria-current=move || (page.get() == Page::Queries).then_some("page")
                        >
                            "Search Queries"
                        </a>
                    </li>
                    <li>
                        <a
                            href="#/animations"
                            class:active=move || page.get() == Page::Animations
                            aria-current=move || (page.get() == Page::Animations).then_some("page")
                        >
                            "Animations"
                        </a>
                    </li>
                    <li>
                        <a
                            href="https://hm-ecaisevcml27.hotcrp.com/"
                            target="_blank"
                            rel="noopener noreferrer"
                        >
                            "HotCRP"
                        </a>
                    </li>
                </ul>
            </nav>
        </header>
        <main>
            {move || match page.get() {
                Page::Home => view! { <Home /> }.into_any(),
                Page::Queries => view! { <SearchQueries /> }.into_any(),
                Page::Animations => view! { <Animations /> }.into_any(),
            }}
        </main>
        <footer class="site-footer">
            <p>
                "© 2027 Ángel Currás Sánchez, "
                <a
                    href="https://hm.edu/index.en.html"
                    target="_blank"
                    rel="noopener noreferrer"
                >
                    "Munich University of Applied Sciences (MUAS)"
                </a>
            </p>
        </footer>
    }
}

#[component]
fn Home() -> impl IntoView {
    view! {
        <section class="hero">
            <h1>{PAPER_TITLE}</h1>
            <p class="conference">{CONFERENCE}</p>
        </section>
        <section>
            <p class="abstract">{ABSTRACT}</p>
            <p class="contact">
                "For more data or detailed results, please reach out by email at "
                <a href=format!("mailto:{EMAIL}")>{EMAIL}</a>
                "."
            </p>
        </section>
    }
}

#[component]
fn SearchQueries() -> impl IntoView {
    view! {
        <section>
            <h2>"Final Search Queries"</h2>
            <div class="query-list">
                <Query
                    source="IEEE Xplore"
                    instructions="Use Advanced Search → Command Search. Apply the 2018–2026 publication-year filter and select Conferences and Journals."
                    query=IEEE_QUERY
                />
                <Query
                    source="ACM Digital Library"
                    instructions="Select The ACM Full-Text Collection. Paste into Advanced Search → View Query Syntax → Edit Query and set the electronic publication date to January 2018 through December 2026."
                    query=ACM_QUERY
                />
                <Query
                    source="arXiv"
                    instructions="Pass the query as the arXiv API search_query parameter. The query includes the 2025–2026 submission date filter."
                    query=ARXIV_QUERY
                />
            </div>
        </section>
    }
}

#[component]
fn Query(source: &'static str, instructions: &'static str, query: &'static str) -> impl IntoView {
    let status = RwSignal::new("Copy");

    let copy = move |ev: leptos::ev::MouseEvent| {
        ev.prevent_default();
        ev.stop_propagation();
        let clipboard = window().navigator().clipboard();
        let promise = clipboard.write_text(query);
        status.set("Copying...");
        spawn_local(async move {
            if JsFuture::from(promise).await.is_ok() {
                status.set("Copied");
            } else {
                status.set("Copy failed");
            }
        });
    };

    view! {
        <details class="query">
            <summary>
                {source}
                <button type="button" class="copy-button" on:click=copy>
                    {move || status.get()}
                </button>
            </summary>
            <p>{instructions}</p>
            <pre><code>{query}</code></pre>
        </details>
    }
}

#[component]
fn Animations() -> impl IntoView {
    view! {
        <section>
            <h2>"Animations"</h2>
            <Animation />
        </section>
    }
}

#[component]
fn Animation() -> impl IntoView {
    view! {
        <svg viewBox="0 0 300 100">
            <circle cx="20" cy="50" r="10" fill="#fc5555">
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

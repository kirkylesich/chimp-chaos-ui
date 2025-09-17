use gloo_net::http::Request;
use serde::{Deserialize, Serialize};
use yew::prelude::*;

#[derive(Properties, PartialEq, Clone)]
pub struct Props {
    pub ns: String,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
struct StatusDto {
    phase: String,
}

#[function_component(ExperimentDetails)]
pub fn experiment_details(props: &Props) -> Html {
    let status = use_state(|| StatusDto {
        phase: "Unknown".into(),
    });
    let ns = props.ns.clone();
    let name = props.name.clone();
    {
        let status = status.clone();
        use_effect_with((ns.clone(), name.clone()), move |(ns, name)| {
            let status = status.clone();
            let ns = ns.clone();
            let name = name.clone();
            wasm_bindgen_futures::spawn_local(async move {
                let url = format!("/api/experiments/{}/{}/status", ns, name);
                if let Ok(resp) = Request::get(&url).send().await {
                    if let Ok(json) = resp.json::<StatusDto>().await {
                        status.set(json);
                    }
                }
            });
            || ()
        });
    }

    let on_run = {
        let ns = props.ns.clone();
        let name = props.name.clone();
        Callback::from(move |_| {
            let ns = ns.clone();
            let name = name.clone();
            wasm_bindgen_futures::spawn_local(async move {
                let url = format!("/api/experiments/{}/{}/run", ns, name);
                let _ = Request::post(&url).send().await;
            });
        })
    };

    html! {
        <div>
            <h2>{format!("Experiment {}/{}", props.ns, props.name)}</h2>
            <div class="card">
                <div class="row"><span>{"Phase:"}</span><strong>{ status.phase.clone() }</strong></div>
                <div class="row">
                    <button onclick={on_run}>{"Run"}</button>
                </div>
            </div>
        </div>
    }
}

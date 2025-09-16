use yew::prelude::*;

#[function_component(Home)]
pub fn home() -> Html {
    html! {
        <div>
            <h2>{"Cluster"}</h2>
            <div class="card">
                <div class="row">
                    <span class="muted">{"Environment info placeholder"}</span>
                </div>
                <div class="row">
                    <span class="muted">{"Kubernetes info will appear here (future)."}</span>
                </div>
            </div>
        </div>
    }
}


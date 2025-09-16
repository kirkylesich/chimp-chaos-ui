use yew::prelude::*;
use yew_router::prelude::*;
use crate::routes::Route;

#[derive(Properties, PartialEq, Clone)]
pub struct ExperimentItemProps {
    pub ns: String,
    pub name: String,
}

#[function_component(ExperimentItem)]
fn experiment_item(props: &ExperimentItemProps) -> Html {
    html! {
        <div class="card">
            <div class="row">
                <strong>{format!("{}/{}", props.ns, props.name)}</strong>
                <Link<Route> to={Route::ExperimentDetails { ns: props.ns.clone(), name: props.name.clone() }}>{"Open"}</Link<Route>>
            </div>
        </div>
    }
}

#[function_component(Experiments)]
pub fn experiments() -> Html {
    let list = vec![
        ("default".to_string(), "exp-sample".to_string()),
    ];
    html! {
        <div>
            <h2>{"Experiments"}</h2>
            { for list.into_iter().map(|(ns, name)| html!{ <ExperimentItem ns={ns} name={name} /> }) }
        </div>
    }
}


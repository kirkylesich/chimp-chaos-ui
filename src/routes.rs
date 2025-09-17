use yew::prelude::*;
use yew_router::prelude::*;

#[derive(Clone, Routable, PartialEq)]
pub enum Route {
    #[at("/")]
    Home,
    #[at("/experiments")]
    Experiments,
    #[at("/experiments/:ns/:name")]
    ExperimentDetails { ns: String, name: String },
    #[not_found]
    #[at("/404")]
    NotFound,
}

pub fn switch(route: Route) -> Html {
    match route {
        Route::Home => html! { <crate::pages::Home /> },
        Route::Experiments => html! { <crate::pages::Experiments /> },
        Route::ExperimentDetails { ns, name } => {
            html! { <crate::pages::ExperimentDetails ns={ns} name={name} /> }
        }
        Route::NotFound => html! { <div>{"Not found"}</div> },
    }
}

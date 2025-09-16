use yew::prelude::*;
use yew_router::prelude::*;

#[function_component(Header)]
pub fn header() -> Html {
    html! {
        <header>
            <div class="row">
                <Link<Route> to={Route::Home}>{"Chimp Chaos"}</Link<Route>>
                <span class="muted">{"UI"}</span>
            </div>
            <nav class="row">
                <Link<Route> to={Route::Experiments}>{"Experiments"}</Link<Route>>
            </nav>
        </header>
    }
}

use crate::routes::Route;


#![forbid(unsafe_code)]
#![deny(warnings)]
#![warn(clippy::pedantic)]

mod comps;
mod pages;
mod routes;

use routes::switch;
use yew::prelude::*;
use yew_router::prelude::*;

#[function_component(App)]
fn app() -> Html {
    html! {
        <BrowserRouter>
          <comps::Header />
          <div class="container">
            <Switch<routes::Route> render={switch} />
          </div>
        </BrowserRouter>
    }
}

fn main() {
    yew::Renderer::<App>::new().render();
}

use web_sys::{MouseEvent, WheelEvent};
use yew::prelude::*;

#[derive(Clone, PartialEq)]
struct Node {
    id: &'static str,
    x: f32,
    y: f32,
}

#[derive(Clone, PartialEq)]
struct Edge(&'static str, &'static str);

#[function_component(Graph)]
fn graph() -> Html {
    let nodes = use_memo((), |_| -> Vec<Node> {
        vec![
            Node {
                id: "gateway",
                x: 100.0,
                y: 120.0,
            },
            Node {
                id: "orders",
                x: 320.0,
                y: 80.0,
            },
            Node {
                id: "payments",
                x: 320.0,
                y: 180.0,
            },
            Node {
                id: "inventory",
                x: 540.0,
                y: 130.0,
            },
            Node {
                id: "notifications",
                x: 540.0,
                y: 40.0,
            },
        ]
    });
    let edges = use_memo((), |_| -> Vec<Edge> {
        vec![
            Edge("gateway", "orders"),
            Edge("gateway", "payments"),
            Edge("orders", "inventory"),
            Edge("orders", "notifications"),
            Edge("payments", "inventory"),
        ]
    });

    let selected = use_state(|| None::<String>);

    let view_x = use_state(|| 0.0f32);
    let view_y = use_state(|| 0.0f32);
    let scale = use_state(|| 1.0f32);

    let is_panning = use_state(|| false);
    let pan_start = use_state(|| (0.0f32, 0.0f32));
    let view_start = use_state(|| (0.0f32, 0.0f32));

    let on_wheel = {
        let scale = scale.clone();
        let view_x = view_x.clone();
        let view_y = view_y.clone();
        Callback::from(move |e: WheelEvent| {
            e.prevent_default();
            let delta = e.delta_y();
            let factor = if delta > 0.0 { 0.9 } else { 1.1 };
            let mut s = *scale;
            s = (s * factor as f32).clamp(0.25, 3.0);
            scale.set(s);
            let _ = (&view_x, &view_y);
        })
    };

    let on_mousedown = {
        let is_panning = is_panning.clone();
        let pan_start = pan_start.clone();
        let view_start = view_start.clone();
        let view_x = view_x.clone();
        let view_y = view_y.clone();
        Callback::from(move |e: MouseEvent| {
            is_panning.set(true);
            pan_start.set((e.client_x() as f32, e.client_y() as f32));
            view_start.set((*view_x, *view_y));
        })
    };

    let on_mouseup = {
        let is_panning = is_panning.clone();
        Callback::from(move |_e: MouseEvent| {
            is_panning.set(false);
        })
    };

    let on_mousemove = {
        let is_panning = is_panning.clone();
        let pan_start = pan_start.clone();
        let view_start = view_start.clone();
        let view_x = view_x.clone();
        let view_y = view_y.clone();
        Callback::from(move |e: MouseEvent| {
            if *is_panning {
                let (sx, sy) = *pan_start;
                let (vx, vy) = *view_start;
                let dx = (e.client_x() as f32 - sx) / 1.0;
                let dy = (e.client_y() as f32 - sy) / 1.0;
                view_x.set(vx + dx);
                view_y.set(vy + dy);
            }
        })
    };

    let on_select = {
        let selected = selected.clone();
        Callback::from(move |id: String| {
            selected.set(Some(id));
        })
    };

    let node_radius = 18.0f32;

    html! {
        <div class="card">
            <div class="row"><span class="muted">{"Interactive Service Graph (mock)"}</span></div>
            <svg
                width="100%" height="420"
                onwheel={on_wheel}
                onmousedown={on_mousedown}
                onmouseup={on_mouseup}
                onmousemove={on_mousemove}
                style="border:1px solid #ddd; background:#fbfbfb; touch-action: none;"
            >
                <g transform={format!("translate({},{}) scale({})", *view_x, *view_y, *scale)}>
                    { for edges.iter().map(|Edge(a,b)| {
                        let from = nodes.iter().find(|n| &n.id==a).unwrap();
                        let to = nodes.iter().find(|n| &n.id==b).unwrap();
                        html!{
                            <line x1={from.x.to_string()} y1={from.y.to_string()} x2={to.x.to_string()} y2={to.y.to_string()} stroke="#bbb" stroke-width="2" />
                        }
                    })}
                    { for nodes.iter().map(|n| {
                        let id = n.id;
                        let (x,y) = (n.x, n.y);
                        let selected_id = (*selected).clone();
                        let is_selected = selected_id.as_ref().map(|s| s==id).unwrap_or(false);
                        let on_click = {
                            let id = id.to_string();
                            let on_select = on_select.clone();
                            Callback::from(move |_e: MouseEvent| on_select.emit(id.clone()))
                        };
                        html!{
                            <g onclick={on_click} cursor="pointer">
                                <circle cx={x.to_string()} cy={y.to_string()} r={node_radius.to_string()} fill={ if is_selected { "#4f46e5" } else { "#2563eb" } } />
                                <text x={(x).to_string()} y={(y+4.0).to_string()} text-anchor="middle" font-size="10" fill="white">{id}</text>
                            </g>
                        }
                    })}
                </g>
            </svg>
            {
                if let Some(id) = (*selected).clone() {
                    html!{ <div class="row"><strong>{format!("Selected: {}", id)}</strong></div> }
                } else { html!{} }
            }
        </div>
    }
}

#[function_component(Home)]
pub fn home() -> Html {
    html! {
        <div>
            <h2>{"Cluster"}</h2>
            <Graph />
        </div>
    }
}

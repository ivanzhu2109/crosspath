use yew::prelude::*;

use crate::pages::{AnalystPage, AdminPage, ViewerPage};

#[function_component(App)]
pub fn app() -> Html {
    let active = use_state(|| "viewer".to_string());
    let set_view = {
        let active = active.clone();
        Callback::from(move |value: String| active.set(value))
    };

    html! {
        <div class="app-shell">
            <nav class="tabs">
                <button onclick={{
                    let set_view = set_view.clone();
                    Callback::from(move |_| set_view.emit("admin".into()))
                }}>{ "Admin" }</button>
                <button onclick={{
                    let set_view = set_view.clone();
                    Callback::from(move |_| set_view.emit("analyst".into()))
                }}>{ "Analyst" }</button>
                <button onclick={Callback::from(move |_| set_view.emit("viewer".into()))}>{ "Viewer" }</button>
            </nav>
            {
                match active.as_str() {
                    "admin" => html!(<AdminPage />),
                    "analyst" => html!(<AnalystPage />),
                    _ => html!(<ViewerPage />),
                }
            }
        </div>
    }
}

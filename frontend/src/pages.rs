use yew::prelude::*;

use crate::components::MetricCard;

#[function_component(AdminPage)]
pub fn admin_page() -> Html {
    html! {
        <section class="page">
            <h2>{ "Admin console" }</h2>
            <div class="grid">
                <MetricCard label="Users" value="3 seeded accounts" />
                <MetricCard label="Imports" value="CSV and JSON batches" />
                <MetricCard label="Segments" value="Saved filter groups" />
            </div>
        </section>
    }
}

#[function_component(AnalystPage)]
pub fn analyst_page() -> Html {
    html! {
        <section class="page">
            <h2>{ "Analyst workspace" }</h2>
            <ul>
                <li>{ "Journey stitching" }</li>
                <li>{ "Top path Sankey data" }</li>
                <li>{ "Funnels and cohorts" }</li>
            </ul>
        </section>
    }
}

#[function_component(ViewerPage)]
pub fn viewer_page() -> Html {
    html! {
        <section class="page">
            <h2>{ "Viewer dashboard" }</h2>
            <p>{ "Read-only metrics rendered from the API." }</p>
        </section>
    }
}

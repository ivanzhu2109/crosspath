use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct MetricCardProps {
    pub label: AttrValue,
    pub value: AttrValue,
}

#[function_component(MetricCard)]
pub fn metric_card(props: &MetricCardProps) -> Html {
    html! {
        <section class="metric-card">
            <span>{ props.label.clone() }</span>
            <strong>{ props.value.clone() }</strong>
        </section>
    }
}

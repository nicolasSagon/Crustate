use askama::Template;
use axum::response::Html;

#[derive(Template)]
#[template(path = "pages/dashboard.html")]
pub struct DashboardTemplate {
    pub project_name: String,
    pub user_name: String,
    pub user_pseudo: String,
}

pub async fn render_dashboard() -> Html<String> {
    let template = DashboardTemplate {
        project_name: "Crustate 🦀".to_string(),
        user_name: "Admin".to_string(),
        user_pseudo: "AN".to_string(),
    };

    let html = template.render().expect("Rendering failed");
    Html(html)
}
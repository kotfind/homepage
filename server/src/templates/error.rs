use askama::Template;

#[derive(Template)]
#[template(path = "error.html")]
pub struct ErrorTemplate {
    pub status: u16,
    pub status_text: &'static str,
    pub title: &'static str,
    pub message: String,
}

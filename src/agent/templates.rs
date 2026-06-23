use askama::Template;

#[derive(Template)]
#[template(path = "coder.md")]
pub struct CoderTemplate<'a> {
    pub working_dir: &'a str,
    pub platform: &'a str,
    pub date: &'a str,
}

use laravel::config::Section;

#[derive(Section)]
pub struct Rentcar {
    #[env("RENTCAR_REFERENCE_DATE")]
    pub reference_date: Option<String>,
}

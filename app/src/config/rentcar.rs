use laravel::config::Section;

#[derive(Section)]
pub struct Rentcar {
    #[env("RENTCAR_REFERENCE_DATE")]
    pub reference_date: Option<String>,
    #[env("BENCH_PROFILE")]
    pub benchmark_profile: Option<String>,
}

impl Rentcar {
    pub fn benchmark_profile_enabled(&self) -> bool {
        self.benchmark_profile.as_deref() == Some("1")
    }
}

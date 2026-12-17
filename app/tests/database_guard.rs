#[test]
fn test_database_url_targets_rentcar_test() {
    let url = app::testing::test_database_url();
    assert!(url.starts_with("postgres://"));
    assert!(url.ends_with("/rentcar_test"));
}

#[test]
fn test_application_only_configures_the_guarded_database() {
    let app = app::testing::create();
    let database = &app.config().database;
    assert_eq!(database.default, "postgres");
    assert_eq!(database.connections.len(), 1);
    let connection = &database.connections["postgres"];
    assert!(connection.read.is_none());
    assert!(connection.write.is_none());
    let laravel::config::database::Source::Url(url) = &connection.source else {
        panic!("test PostgreSQL connection must be configured by URL");
    };
    assert!(url == &app::testing::test_database_url());
}

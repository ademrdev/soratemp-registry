    #[test]
    fn postgres_requires_database_url() {
        let err = AppConfig::from_map(&vars(&[("APP_DATABASE_KIND", "postgres")])).unwrap_err();
        assert_eq!(err.problems.len(), 1);
        assert!(err.problems[0].contains("DATABASE_URL"));
    }

    #[test]
    fn postgres_url_is_secret_and_validated() {
        let config = AppConfig::from_map(&vars(&[
            ("APP_DATABASE_KIND", "postgres"),
            ("DATABASE_URL", "postgres://user:hunter2@localhost:5432/app"),
        ]))
        .unwrap();
        let debug = format!("{:?}", config.database);
        assert!(!debug.contains("hunter2"), "{debug}");
        match config.database {
            DatabaseConfig::Postgres { url } => {
                assert!(url.expose().contains("hunter2"));
            }
            other => panic!("expected postgres, got {other:?}"),
        }

        let err = AppConfig::from_map(&vars(&[
            ("APP_DATABASE_KIND", "postgres"),
            ("DATABASE_URL", "sqlite://data/app.db"),
        ]))
        .unwrap_err();
        assert!(err.problems[0].contains("DATABASE_URL"));
    }

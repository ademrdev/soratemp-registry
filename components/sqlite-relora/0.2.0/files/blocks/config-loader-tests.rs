    #[test]
    fn defaults_run_locally_with_sqlite() {
        let config = AppConfig::from_map(&vars(&[])).unwrap();
        assert_eq!(config.bind_addr, SocketAddr::from(([127, 0, 0, 1], 3000)));
        assert_eq!(
            config.database,
            DatabaseConfig::Sqlite {
                path: "data/app.db".to_owned()
            }
        );
        assert_eq!(config.log_level, "info");
        assert_eq!(config.public.app_name, "{{project_name}}");
        assert_eq!(config.public.environment, "development");
    }

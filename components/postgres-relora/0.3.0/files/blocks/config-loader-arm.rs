        "postgres" => match get(vars, "DATABASE_URL") {
            Some(url) if url.starts_with("postgres://") || url.starts_with("postgresql://") => {
                Some(DatabaseConfig::Postgres {
                    url: crate::SecretString::new(url),
                })
            }
            Some(_) => {
                problems.push("DATABASE_URL must be a postgres:// or postgresql:// URL".to_owned());
                None
            }
            None => {
                problems
                    .push("DATABASE_URL is required when APP_DATABASE_KIND=postgres".to_owned());
                None
            }
        },

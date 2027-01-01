        "sqlite" | "" => Some(DatabaseConfig::Sqlite {
            path: get(vars, "APP_SQLITE_PATH")
                .unwrap_or("data/app.db")
                .to_owned(),
        }),

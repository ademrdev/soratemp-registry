        DatabaseConfig::Postgres { url } => {
            let repository = PostgresNoteRepository::connect(url.expose())
                .await
                .context("could not connect to PostgreSQL")?;
            let migrator = repository.migrator();
            run_with(cli, repository, &migrator, allow_seed).await
        }

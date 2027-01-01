        DatabaseConfig::Sqlite { path } => {
            let repository = SqliteNoteRepository::connect(path)
                .await
                .context("could not open SQLite database")?;
            let migrator = repository.migrator();
            run_with(cli, repository, &migrator, allow_seed).await
        }

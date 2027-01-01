        DatabaseConfig::Postgres { url } => {
            let repository = PostgresNoteRepository::connect(url.expose())
                .await
                .context("could not connect to PostgreSQL")?;
            let readiness: std::sync::Arc<dyn ReadinessCheck> =
                std::sync::Arc::new(repository.migrator());
            let use_cases = std::sync::Arc::new(NotesUseCases::new(repository));
            let public_config =
                PublicConfig::new(public.app_name.clone(), public.environment.clone());
            incoming_http_axum::serve(bind_addr, use_cases, public_config, readiness)
                .await
                .context("HTTP server failed")
        }

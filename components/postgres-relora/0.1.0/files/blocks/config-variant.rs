    /// PostgreSQL database.
    Postgres {
        /// Connection string. A secret: never logged, redacted
        /// in `Debug` output.
        url: SecretString,
    },

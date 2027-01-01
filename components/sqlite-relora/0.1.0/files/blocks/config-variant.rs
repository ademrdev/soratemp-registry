    /// SQLite file database (the default backend: no external
    /// service needed to run).
    Sqlite {
        /// Path to the database file. Parent directories are
        /// created on connect by the adapter.
        path: String,
    },

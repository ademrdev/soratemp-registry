# PostgreSQL adapter tests (ignored by default; needs DATABASE_URL
# pointing at a throwaway database).
test-postgres:
    cargo nextest run -p outgoing-postgres-relora --run-ignored only

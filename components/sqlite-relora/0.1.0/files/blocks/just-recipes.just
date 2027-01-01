# SQLite adapter tests, including the shared conformance suite
# against a real (temporary) database file.
test-sqlite:
    cargo nextest run -p outgoing-sqlite-relora

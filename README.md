# cwh3cloud-rust-demo

Demo Laravel Rust app to test CWH3 Cloud. It starts from the [Laravel Rust starter](https://github.com/laravel/rust).

## How it deploys

Every push to `main` runs `.github/workflows/build.yml` in GitHub Actions. It compiles the app, builds the frontend, audits dependencies, and attaches `site-build.tar.gz` to a release named `build-<commit>`. CWH3 Cloud deploys from those releases. Nothing is compiled on the server.

## Local development

```
cp .env.example .env
npm ci && npm run build
cargo run
```

Set `DATABASE_URL` in `.env` to a local Postgres database. Tests: `cargo test`.

## Contributing

This repo is public. Install the secret-scanning hooks before your first commit:

```
pip install pre-commit && pre-commit install
```

## License

MIT. See [LICENSE](LICENSE).

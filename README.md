# cwh3cloud-rust-demo

Demo Laravel Rust app to test CWH3 Cloud. It starts from the [Laravel Rust starter](https://github.com/laravel/rust).

## How it deploys

Every push to `main` runs `.github/workflows/build.yml` in GitHub Actions. It compiles the app, builds the frontend, audits dependencies, and attaches `site-build.tar.gz` to a release named `build-<commit>`. CWH3 Cloud deploys from those releases. Nothing is compiled on the server.

## Signing in

Every page except `/up` needs an account, and there is no public sign-up. To create an account, or to choose a new password for one, run this command with the person's email address:

```
users:invite someone@example.com
```

On the server, run it from the Site's Commands page in the Console. Locally, put `cargo run -- ` in front. It prints a link that opens a page to choose a password. The link works once, for 30 minutes, and a new link replaces the last one. The password itself is never typed into a command, because the Console keeps each command and its output.

To open the demo to everyone, remove the `Authenticate` middleware in `src/routes/web.rs`.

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

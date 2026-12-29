# Contributing

Hi there! We're thrilled that you'd like to contribute to this project.

## How to Contribute

1. Fork the repository.
2. Clone your fork.
3. Create a new branch: `git checkout -b my-feature`.
4. Make changes and commit them.
5. Run the local checks (same gate as CI) before you push:

   ```bash
   ./scripts/check.sh
   ```

   This runs `cargo fmt --check`, `cargo clippy -D warnings`, and `cargo test --workspace`.
6. Push to your fork.
7. Create a Pull Request targeting the `dev` branch only.

## License

By contributing, you agree your changes will be licensed under **MIT License**.

Thank you!

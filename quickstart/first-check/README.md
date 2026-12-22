# Gybernaty Lab first check

With stable Rust (edition 2024), run from this directory.

```sh
cargo run --locked
```

Cargo may download the locked dependencies on first build. Use `cargo run --locked --offline` with cached dependencies to stay entirely offline. The default example checks a synthetic energy deficit of 25 Wh against a local receipt.

## Check the live service

With curl installed, run the following command.

```sh
cargo run --locked -- --live
```

The client gets the synthetic `energy-balance` challenge from `https://code.decentralizedsocial.dev/forge/lab/v1/challenges/energy-balance`. It subtracts consumption from generation and posts only the task ID, day and answer to `verify_solution` at `/forge/lab/v1/call` on the same host. No account is needed.

Each request allows 18 seconds and 16 KiB, with no redirects or retries. The client honors `HTTPS_PROXY`. Success requires a matching ID and day, a correct answer, no publication and no DSP credit. A failed check exits with a nonzero status.

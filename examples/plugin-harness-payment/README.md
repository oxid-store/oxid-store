# Plugin Wasm: `harness-payment`

A fake payment plugin for the development harness (`scripts/harness/`). It never touches the network.
It is for tests only: do not install it in a real store.

Build with `scripts/harness/plugins/build.sh` (Docker), which writes `scripts/harness/.build/harness-payment.oxid`.
See `scripts/harness/README.md` for how it behaves.

# Contributing

Thank you for your interest in contributing to Fedimint Escrow!

Contributions are welcome, including bug fixes, improvements, tests, documentation, and new features. This guide covers the development workflow and project-specific considerations to keep in mind when making changes.

## Getting Started

The project uses Nix to provide a reproducible development environment. Follow the [Getting Started](README.md#getting-started) instructions in the README to install Nix and enter the development shell.

Once inside the shell, you can build and test the project:

```bash
just build
just test
```

To run a local federation with the escrow module enabled, use the full development shell:

```bash
nix develop .#full
just mprocs
```

## Development Workflow

Before submitting changes, make sure they follow the existing code conventions and include appropriate tests and documentation.

The following commands are available:

| Command | Purpose |
| --- | --- |
| `just format` | Format the code |
| `just lint` | Run the project's pre-commit checks |
| `just build` | Build the workspace |
| `just test` | Build and run tests |
| `just clippy` | Run Clippy with warnings treated as errors |
| `just final-ci-test` | Run the full CI verification suite |

The full CI suite includes linting, Clippy, workspace builds, tests, documentation checks, and WASM checks.

If you change client code, consider the supported WASM and mobile targets as well. The repository provides `just ci-wasm` and `just ci-mobile` for these checks.

## Project-Specific Considerations

Fedimint Escrow is a protocol module that holds funds and enforces contract rules across federation guardians. Changes to its behavior must be considered carefully.

### Consensus and contract state

- Consensus-critical logic must be deterministic. Do not use local system time, randomness, or nondeterministic iteration when determining contract outcomes.
- Use federation consensus time for timeout and resolution-period checks.
- Keep contract state transitions consistent. `check_resolution` contains the shared resolution rules used by the client and server, while `EscrowContract::transition` applies status changes.
- Changes to contract validation, resolution rules, or payout behavior must account for consensus compatibility and may require a consensus version transition.

### Signatures and authorization

- Changes to `compute_escrow_message`, `compute_contract_hash`, or their inputs can affect existing signatures and contract identifiers.
- Preserve the exact encoding of signed data, including key representations and number encoding.
- Changes to delegated authorization must preserve the relationship between the acting key, authorized action, escrow, and transaction submitter.
- Treat changes to release, refund, arbiter authorization, and payout claiming as security-sensitive.

### Serialization and persisted data

- Changes to encoded types, enum variants, or database structures can affect existing contracts and stored state.
- Consider serialization compatibility and database migrations before changing persisted representations.
- Avoid reordering, removing, or renaming existing enum variants when their encoded representation depends on declaration order.

### Arbiter consortium

Changes to FROST DKG, signing, session state, or transport can affect coordination between arbiters. Preserve the existing verification requirements and ensure that a completed group signature is valid against the contract's arbiter key.

For more detail on the protocol and its implementation, refer to the escrow module documentation and the relevant code in `escrow-common`, `escrow-server`, and `escrow-client`.

## Pull Requests

Submit contributions through GitHub pull requests.

A pull request should:

- Explain the problem being addressed and the changes made.
- Include tests for new behavior and relevant regression cases.
- Update documentation when public behavior, APIs, or protocol details change.
- Identify any impact on consensus, signatures, authorization, payouts, or compatibility.
- Complete the pull request checklist.

All pull requests go through automated CI checks and maintainer review. Changes may be requested before a pull request is approved.

## License

By contributing to Fedimint Escrow, you agree that your contributions are licensed under the project's [MIT license](LICENSE.md).

# Fedimint Escrow Module

A [Fedimint](https://fedimint.org) module that lets two parties lock ecash in a
contract held by the federation and settle it with signatures, or with an
arbiter if they disagree.

## How it works

1. **Create.** The funder locks `amount` of ecash in a contract that names the
   recipient, an arbiter, the arbiter fee and fee keys, a timeout, a resolution
   period and a default fallback.
2. **Settle by agreement.** Before any dispute, the recipient can release the
   funds with the funder's signature, or the funder can get refund with the
   recipient's signature. The funds are paid out directly.
3. **Dispute.** After the timeout, either party can engage the arbiter. The
   contract becomes `Disputed` and the arbiter has the resolution period to
   rule.
4. **Arbiter ruling.** The arbiter signs an outcome: `release`, `refund` or
   `split` (in basis points). Any key in the contract can submit the signed
   decision. The arbiter fee is split between the fee keys, and the rest goes
   to a claim pool.
5. **Claim.** Each key in the claim pool claims its own share.
6. **Fallback.** If the arbiter is silent past the deadline, the configured
   fallback applies: swap to a successor arbiter (up to 3, each with a new
   deadline), refund, or a fixed split. Fallback payouts carry no arbiter fee.

All signatures are BIP-340 Schnorr over tagged SHA-256 messages that include the
federation id, escrow id and contract hash. Time comes from a federation
consensus clock (guardian votes, one-minute steps).

## Features

- **Arbiter consortiums.** A group of 4 to 16 arbiters can act as one arbiter
  using FROST threshold signatures (`frost-secp256k1-tr`). The federation only
  sees one ordinary Schnorr signature, so consortiums need no server support.
  The DKG runs over [iroh](https://iroh.computer) (the transport is pluggable
  via the `DkgTransport` trait), key shares are encrypted at rest, and signing
  rotates the coordinator if one is offline.
- **Fallback policies.** `refund`, `split`, or a chain of successor arbiters.
- **External keys.** A key the app holds itself (browser, hardware, another
  wallet) can act in a contract by signing a delegation. The client signs the
  transaction with a derived submitter key. See [Delegation Authorization](/docs/escrow_module.md#delegated-authorization).
- **Per-key claim pool.** Everyone entitled to a payout claims it separately.
- **Pagination.** Contracts can be listed by key, ordered by escrow id.
- **Read-only access.** Apps and services can read contracts, claim pools and
  the federation time without joining the federation. See
  [Reading without a wallet](#reading-without-a-wallet).

## Repository layout

| Crate | Purpose |
|---|---|
| `escrow-common` | Shared contract types, signed messages, hashing, and validation rules that define what is allowed. |
| `escrow-server` | The guardian side: stores contracts, checks every transaction against the rules. |
| `escrow-client` | The client side: state machines, the RPC handler for apps, the FROST consortium code, and the CLI commands (behind the `cli` feature). |
| `escrow-reader` | Read-only access to a federation from an invite code, with no wallet or database. Also holds the `EscrowFederationApi` trait that the client uses. |
| `escrow-tests` | Integration tests with devimint test federations |
| `fedimintd`, `cli` | Wrapper around Fedimint `fedimintd` & `fedimint-cli` enabling escrow module, run by federations |
| `docs` | Module documentation: [`escrow_module.md`](docs/escrow_module.md) and [`api.md`](docs/api.md). |

Escrow Docs [`docs/escrow_module.md`](docs/escrow_module.md).


## Getting started

The project uses [Nix](https://nixos.org) to provide a reproducible development environment. The Rust toolchain, `just`, and other required tools are managed by `flake.nix`, so local development and CI use the same environment.

### 1. Install Nix

If you don't have Nix installed, use the [Determinate installer](https://github.com/DeterminateSystems/nix-installer), which enables flakes by default:

```bash
curl --proto '=https' --tlsv1.2 -sSf -L https://install.determinate.systems/nix | sh -s -- install
```

Open a new terminal after installation.

### 2. Set up the development environment

```bash
git clone https://github.com/fedimint/fedimint-escrow
cd fedimint-escrow
nix develop
```

The initial setup downloads several gigabytes and may take a few minutes.

### 3. Build and test

```bash
just build
just test
```

### 4. Test Escrow CLI

```bash
just mprocs
```

This starts a local federation with the escrow module enabled. See CLI examples to interact with the federation.

If that complaints, use the full development shell instead:

```bash
nix develop .#full
```

### Before opening a pull request

```bash
just final-ci-check
```

It runs all of the tests, builds CI does, ensure it passes locally!

Run `just --list` to get a list of recipes.

Run `just format` to automatically fix formatting issues. See [CONTRIBUTING.md](CONTRIBUTING.md) for contribution guidelines.

## CLI examples

Times are in seconds, fees and amounts in sats.

```bash
fedimint-cli module escrow create \
  --recipient-key <pubkey> --arbiter-key <pubkey> \
  --arbiter-fee 1000 --arbiter-fee-key <pubkey> \
  --amount-sats 100000 --timeout 3600 --resolution-deadline 86400 \
  --default-fallback refund

fedimint-cli module escrow get-contract --escrow-id <id>
fedimint-cli module escrow engage-arbiter --escrow-id <id>
fedimint-cli module escrow submit-arbiter-decision \
  --escrow-id <id> --outcome split:6000:4000 --arbiter-signature <sig>
fedimint-cli module escrow claim-payout --escrow-id <id>
fedimint-cli module escrow trigger-fallback --escrow-id <id>
```

Accepted values:

- `--outcome`: `release`, `refund` or `split:<funder_bps>:<recipient_bps>`
  (the two numbers must add up to 10000).
- `--default-fallback`: `refund`, `split:<funder_bps>:<recipient_bps>` or
  `swap:<arbiter_key>:<fee_sats>:<fee_keys>[;...]`.

## Server API

`get_contract`, `get_claim_amount`, `list_contract_by_key` and
`consensus_unix_time`. The details are in [`docs/api.md`](docs/api.md).

## Contributing

Bug reports, questions and pull requests are welcome. Please read [CONTRIBUTING.md](CONTRIBUTING.md)

## License

[MIT License](LICENSE)

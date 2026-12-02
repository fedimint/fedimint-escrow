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

## Repository layout

| Crate | Purpose |
|---|---|
| `escrow-common` | Contract types, messages, hashing and the state rules shared by client and server |
| `fedimint-escrow-server` | Guardian module |
| `client` | Client module, state machines, CLI (`cli` feature), RPC handler, FROST consortium code |
| `escrow-tests` | Integration tests |
| `fedimintd`, `fedimint-cli` | Binaries with the escrow module added |

Escrow Docs [`docs/escrow_module.md`](docs/escrow_module.md).

## Getting started

```bash
nix develop
just build
just test
just mprocs    # dev federation with the escrow-enabled fedimintd / fedimint-cli
```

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
`consensus_unix_time`.

## License

MIT

## Escrow Module API Endpoints

### Get Contract Endpoint
- **Endpoint**: `get_contract`
- **Arguments**: [`GetContractParams`](https://docs.rs/fedimint-escrow-common/?search=GetContractParams) - Contains the `escrow_id`
- **Returns**: `Option<`[`EscrowContract`](https://docs.rs/fedimint-escrow-common/?search=EscrowContract)`>` - The contract if it exists
- **Purpose**: Returns the contract of an escrow, including its current status.

### Get Claim Amount Endpoint
- **Endpoint**: `get_claim_amount`
- **Arguments**: [`GetClaimAmount`](https://docs.rs/fedimint-escrow-common/?search=GetClaimAmount) - Contains the `escrow_id`
- **Returns**: `Option<`[`ClaimPool`](https://docs.rs/fedimint-escrow-common/?search=ClaimPool)`>` - The entries that are not claimed yet
- **Purpose**: Returns who can still claim how much after a contract was resolved. `None` if there is no pool.

### List Contracts By Key Endpoint
- **Endpoint**: `list_contract_by_key`
- **Arguments**: [`ListContractParams`](https://docs.rs/fedimint-escrow-common/?search=ListContractParams) - A public key and a federation id (the federation id is not used by the server)
- **Returns**: `Vec<`[`EscrowContract`](https://docs.rs/fedimint-escrow-common/?search=EscrowContract)`>` - Contracts that have the key in them
- **Purpose**: Lists the contracts that contain one key: the escrow key by default, or the key you pass (pass the arbiter fee key to list the contracts where you are a fee key). Results are ordered by escrow_id. To page, pass limit and the last escrow_id of the previous page as last_seen.

### Consensus Unix Time Endpoint
- **Endpoint**: `consensus_unix_time`
- **Arguments**: None
- **Returns**: `u64` - Federation time in seconds
- **Purpose**: Returns the time the escrow module uses for timeouts. It moves in steps of one minute and is 0 until the first votes are in.

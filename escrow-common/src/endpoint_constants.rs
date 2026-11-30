use fedimint_core::config::FederationId;
use fedimint_core::encoding::{Decodable, Encodable};
use fedimint_core::secp256k1::PublicKey;
use serde::{Deserialize, Serialize};

use crate::EscrowId;

pub const GET_CONTRACT_ENDPOINT: &str = "get_contract";
pub const GET_CLAIM_AMOUNT_ENDPOINT: &str = "get_claim_amount";
pub const LIST_CONTRACT_BY_KEY_ENDPOINT: &str = "list_contract_by_key";
pub const CONSENSUS_UNIX_TIME_ENDPOINT: &str = "consensus_unix_time";

/// Parameters for retrieving an escrow contract.
#[derive(Debug, Clone, Serialize, Deserialize, Encodable, Decodable)]
pub struct GetContractParams {
    /// ID of the escrow contract to retrieve.
    pub escrow_id: EscrowId,
}

/// Parameters for retrieving the claim pool of an escrow contract.
#[derive(Debug, Clone, Serialize, Deserialize, Encodable, Decodable)]
pub struct GetClaimAmount {
    /// ID of the escrow contract whose claim pool is requested.
    pub escrow_id: EscrowId,
}
/// Parameters for listing escrow contracts associated with a public key.
#[derive(Debug, Clone, Serialize, Deserialize, Encodable, Decodable)]
pub struct ListContractParams {
    /// Public key associated with the contracts to list.
    pub pubkey: PublicKey,
    /// Federation id the client have joined
    pub federation_id: FederationId,
    /// Maximum number of contracts to return.
    pub limit: Option<u32>,
    /// Last seen escrow ID used as a pagination cursor.
    pub last_seen: Option<EscrowId>,
}

//! Read-only access to the escrow module of a federation.
//!
//! An [`EscrowReader`] is the read path of a Fedimint client.
//! It needs no database and no joined wallet, and it cannot sign or spend. It
//! learns the guardians from an invite code, checks the config it downloads
//! against the federation id in that invite, and then asks the guardians for
//! escrow data. Every answer is accepted only when a threshold of guardians
//! give the same one (see [`crate::api::EscrowFederationApi`]).

use std::fmt;

use fedimint_api_client::api::{ClientConfigDownloadError, DynModuleApi, FederationError};
use fedimint_api_client::download_from_invite_code;
use fedimint_connectors::ConnectorRegistry;
use fedimint_core::config::FederationId;
use fedimint_core::invite_code::InviteCode;
use fedimint_core::secp256k1::PublicKey;
use fedimint_escrow_common::endpoint_constants::{
    GetClaimAmount, GetContractParams, ListContractParams,
};
use fedimint_escrow_common::{ClaimPool, EscrowContract, EscrowId, KIND};

use crate::api::EscrowFederationApi;

#[derive(Debug, thiserror::Error)]
pub enum ReaderError {
    /// The guardians could not be reached, or the config did not match the
    /// federation id of the invite.
    #[error("could not download the federation config: {0}")]
    Config(#[from] ClientConfigDownloadError),
    /// The federation does not run the escrow module.
    #[error("the federation has no escrow module")]
    NoEscrowModule,
    /// A request to the guardians failed, or a threshold of them did not agree.
    #[error("federation request failed: {0}")]
    Federation(#[from] FederationError),
    /// The guardians have not voted on the time yet, so deadlines cannot be
    /// judged.
    #[error("the federation time is not available yet")]
    TimeNotAvailable,
}

/// A read-only view of one federation's escrow module.
#[derive(Clone)]
pub struct EscrowReader {
    federation_id: FederationId,
    api: DynModuleApi,
}

impl fmt::Debug for EscrowReader {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("EscrowReader")
            .field("federation_id", &self.federation_id)
            .finish_non_exhaustive()
    }
}

impl EscrowReader {
    /// Connects to the federation named by `invite`, with a connector registry
    /// built from the client defaults and the environment.
    ///
    /// A process that reads from several federations should build one
    /// [`ConnectorRegistry`] and call [`Self::connect_with`] instead.
    pub async fn connect(invite: &InviteCode) -> Result<Self, ReaderError> {
        let connectors = ConnectorRegistry::build_from_client_env().bind().await;
        Self::connect_with(&connectors, invite).await
    }

    /// Connects to the federation named by `invite` through `connectors`.
    ///
    /// `download_from_invite_code` retries with a backoff, so this can take a
    /// while when the federation is down. Callers that must not wait should
    /// wrap it in a timeout.
    pub async fn connect_with(
        connectors: &ConnectorRegistry,
        invite: &InviteCode,
    ) -> Result<Self, ReaderError> {
        let (config, api) = download_from_invite_code(connectors, invite).await?;

        let (instance_id, _) = config
            .modules
            .iter()
            .find(|(_, module)| module.kind() == &KIND)
            .ok_or(ReaderError::NoEscrowModule)?;

        Ok(Self {
            federation_id: config.global.calculate_federation_id(),
            api: api.with_module(*instance_id),
        })
    }

    pub fn federation_id(&self) -> FederationId {
        self.federation_id
    }

    /// The federation time in unix seconds: the highest value a threshold of
    /// guardians has reached, in one-minute steps.
    pub async fn federation_unix_time(&self) -> Result<u64, ReaderError> {
        match self.api.consensus_unix_time().await? {
            0 => Err(ReaderError::TimeNotAvailable),
            time => Ok(time),
        }
    }

    /// The contract with this id, or `None` if the federation has none (yet).
    pub async fn contract(
        &self,
        escrow_id: EscrowId,
    ) -> Result<Option<EscrowContract>, ReaderError> {
        Ok(self
            .api
            .get_contract(GetContractParams { escrow_id })
            .await?)
    }

    /// The claim pool of this contract, or `None` if no ruling or fallback has
    /// written one, or every entry was already claimed.
    pub async fn get_claim_pool(
        &self,
        escrow_id: EscrowId,
    ) -> Result<Option<ClaimPool>, ReaderError> {
        Ok(self
            .api
            .get_claim_amount(GetClaimAmount { escrow_id })
            .await?)
    }

    /// The contracts that name `pubkey` (a party, the arbiter or a fee key),
    /// paged with `limit` and `last_seen`.
    pub async fn contracts_by_key(
        &self,
        pubkey: PublicKey,
        limit: Option<u32>,
        last_seen: Option<EscrowId>,
    ) -> Result<Vec<EscrowContract>, ReaderError> {
        Ok(self
            .api
            .list_contracts_by_key(ListContractParams {
                pubkey,
                federation_id: self.federation_id,
                limit,
                last_seen,
            })
            .await?)
    }
}

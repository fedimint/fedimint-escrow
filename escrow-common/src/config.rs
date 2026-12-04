use std::fmt;

use fedimint_core::core::ModuleKind;
use fedimint_core::encoding::{Decodable, Encodable};
use fedimint_core::{Amount, plugin_types_trait_impl_config};
use serde::{Deserialize, Serialize};

use crate::EscrowCommonInit;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EscrowConfig {
    pub private: EscrowConfigPrivate,
    pub consensus: EscrowConfigConsensus,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EscrowConfigPrivate;

#[derive(Clone, Debug, Serialize, Deserialize, Decodable, Encodable)]
pub struct EscrowConfigConsensus {
    pub fee_consensus: EscrowFeeConsensus,
}

/// Fee the federation charges when an escrow contract is created.
#[derive(Clone, Debug, Eq, PartialEq, Hash, Serialize, Deserialize, Decodable, Encodable)]
pub struct EscrowFeeConsensus {
    pub base: Amount,
    pub per_key: Amount,
}

impl Default for EscrowFeeConsensus {
    fn default() -> Self {
        Self {
            base: Amount::from_sats(1),
            per_key: Amount::from_msats(100),
        }
    }
}

impl EscrowFeeConsensus {
    pub fn creation_fee(&self, num_keys: usize) -> Amount {
        Amount::from_msats(
            self.base
                .msats
                .saturating_add(self.per_key.msats.saturating_mul(num_keys as u64)),
        )
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, Encodable, Decodable, Hash)]
pub struct EscrowClientConfig {
    pub fee_consensus: EscrowFeeConsensus,
}

plugin_types_trait_impl_config!(
    EscrowCommonInit,
    EscrowConfig,
    EscrowConfigPrivate,
    EscrowConfigConsensus,
    EscrowClientConfig
);

impl std::fmt::Display for EscrowClientConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "EscrowClientConfig")
    }
}

#[cfg(test)]
mod tests {
    use fedimint_core::module::registry::ModuleDecoderRegistry;

    use super::*;

    #[test]
    fn default_creation_fee() {
        let fee = EscrowFeeConsensus::default();

        assert_eq!(fee.base, Amount::from_sats(1));
        assert_eq!(fee.per_key, Amount::from_msats(100));
        assert_eq!(fee.creation_fee(0), Amount::from_msats(1_000));
        // funder, recipient, arbiter and one fee key
        assert_eq!(fee.creation_fee(4), Amount::from_msats(1_400));
    }

    #[test]
    fn every_key_adds_exactly_one_per_key_fee() {
        let fee = EscrowFeeConsensus::default();

        for keys in 0..=70 {
            assert_eq!(
                fee.creation_fee(keys + 1).msats - fee.creation_fee(keys).msats,
                fee.per_key.msats
            );
        }
    }

    #[test]
    fn zero_fee_config_charges_nothing() {
        let fee = EscrowFeeConsensus {
            base: Amount::ZERO,
            per_key: Amount::ZERO,
        };

        assert_eq!(fee.creation_fee(70), Amount::ZERO);
    }

    #[test]
    fn creation_fee_saturates_instead_of_overflowing() {
        let fee = EscrowFeeConsensus {
            base: Amount::from_msats(u64::MAX),
            per_key: Amount::from_msats(u64::MAX),
        };

        assert_eq!(fee.creation_fee(usize::MAX), Amount::from_msats(u64::MAX));
    }

    #[test]
    fn client_config_roundtrips_through_consensus_encoding() {
        let config = EscrowClientConfig {
            fee_consensus: EscrowFeeConsensus {
                base: Amount::from_msats(1_234),
                per_key: Amount::from_msats(56),
            },
        };

        let bytes = config.consensus_encode_to_vec();
        let decoded =
            EscrowClientConfig::consensus_decode_whole(&bytes, &ModuleDecoderRegistry::default())
                .unwrap();

        assert_eq!(decoded, config);
    }
}

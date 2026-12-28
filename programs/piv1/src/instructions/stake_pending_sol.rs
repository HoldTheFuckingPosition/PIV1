//! Protected historical-principal SOL conversion; pending contributions stay put.
use anchor_lang::solana_program::program_error::ProgramError;
pub const STAKE_PENDING_SOL_SELECTOR: [u8; 8] = *b"PIV1SP01";
pub const STAKE_PENDING_SOL_DATA_LEN: usize = 25;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct StakePendingSolParameters {
    pub native_lamports: u64,
    pub caller_minimum_pool_tokens_out: u64,
}
impl StakePendingSolParameters {
    pub fn decode(data: &[u8]) -> Result<Self, ProgramError> {
        if data.len() != STAKE_PENDING_SOL_DATA_LEN || data[..8] != STAKE_PENDING_SOL_SELECTOR || data[8] != 1 {
            return Err(ProgramError::InvalidInstructionData);
        }
        Ok(Self { native_lamports: u64::from_le_bytes(data[9..17].try_into().unwrap()),
            caller_minimum_pool_tokens_out: u64::from_le_bytes(data[17..25].try_into().unwrap()) })
    }
    pub fn encode(self) -> [u8; STAKE_PENDING_SOL_DATA_LEN] {
        let mut data = [0; STAKE_PENDING_SOL_DATA_LEN]; data[..8].copy_from_slice(&STAKE_PENDING_SOL_SELECTOR);
        data[8] = 1; data[9..17].copy_from_slice(&self.native_lamports.to_le_bytes());
        data[17..25].copy_from_slice(&self.caller_minimum_pool_tokens_out.to_le_bytes()); data
    }
}

instruction_marker!(pub StakePendingSol);

/// Both instructions bind the exact placement and an explicit, per-call cap.
/// IB02 integrates the entire initial pending position before placing its SOL.
pub const SPONSORED_STAKE_SELECTOR: [u8; 8] = *b"PIV1SP02";
pub const BOOTSTRAP_AND_STAKE_SELECTOR: [u8; 8] = *b"PIV1IB02";
pub const SPONSORED_STAKE_DATA_LEN: usize = 33;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SponsoredStakeParameters {
    pub bootstrap: bool,
    pub placement: StakePendingSolParameters,
    pub maximum_sponsor_lamports: u64,
}

impl SponsoredStakeParameters {
    pub fn decode(data: &[u8]) -> Result<Self, ProgramError> {
        if data.len() != SPONSORED_STAKE_DATA_LEN || data[8] != 1 {
            return Err(ProgramError::InvalidInstructionData);
        }
        let bootstrap = data[..8] == BOOTSTRAP_AND_STAKE_SELECTOR;
        if !bootstrap && data[..8] != SPONSORED_STAKE_SELECTOR {
            return Err(ProgramError::InvalidInstructionData);
        }
        let read = |bytes: &[u8]| bytes.try_into().map(u64::from_le_bytes)
            .map_err(|_| ProgramError::InvalidInstructionData);
        Ok(Self {
            bootstrap,
            placement: StakePendingSolParameters {
                native_lamports: read(&data[9..17])?,
                caller_minimum_pool_tokens_out: read(&data[17..25])?,
            },
            maximum_sponsor_lamports: read(&data[25..33])?,
        })
    }

    pub fn encode(self) -> [u8; SPONSORED_STAKE_DATA_LEN] {
        let mut data = [0; SPONSORED_STAKE_DATA_LEN];
        data[..25].copy_from_slice(&self.placement.encode());
        data[..8].copy_from_slice(if self.bootstrap {
            &BOOTSTRAP_AND_STAKE_SELECTOR
        } else {
            &SPONSORED_STAKE_SELECTOR
        });
        data[25..].copy_from_slice(&self.maximum_sponsor_lamports.to_le_bytes());
        data
    }
}

//! Permissionless immediate SOL withdrawal from the authenticated Jito reserve.
//! The cost hypothesis applies only to new prototype withdrawals.
use crate::{
    accounts::{rent_floor, STAKE_PROGRAM_ID},
    errors::{Piv1Error, Piv1Result},
    instruction_errors::piv1_error_code,
    integrations::{
        jito_identity::{AuthenticatedJitoIdentity, RawFee},
        jito_withdrawal_preparation::Ratio,
        liquidity::{exact_book_debit, largest_safe_input, SwapReceipt},
    },
};
use anchor_lang::{
    prelude::{AccountInfo, Pubkey, Rent},
    solana_program::{
        entrypoint::ProgramResult,
        instruction::{AccountMeta, Instruction},
        program_error::ProgramError,
        system_program, sysvar,
    },
};

pub const SELECTOR: [u8; 8] = *b"PIV1RS01";
pub const PROVISIONAL_COST_BPS: u64 = 15;

#[derive(Clone, Copy)]
pub(crate) struct Quote {
    pub receipt: SwapReceipt,
    pub fee_units: u64,
    pub burned_units: u64,
}

pub(crate) fn quote(
    historical: u64,
    total: u64,
    supply: u64,
    shortfall: u64,
    fee: RawFee,
) -> Piv1Result<Quote> {
    let q = derive_receipt(historical, total, supply, shortfall, fee)?;
    let debit = q.receipt.official_book_debit_lamports;
    let cost = debit
        .checked_sub(q.receipt.actual_native_output_lamports)
        .ok_or(Piv1Error::InvalidCustodyObservation)?;
    // A u64 widened to u128 times at most 10,000 always fits.
    if u128::from(fee.numerator) * 10_000
        > u128::from(fee.denominator) * u128::from(PROVISIONAL_COST_BPS)
        || u128::from(cost) * 10_000 > u128::from(debit) * u128::from(PROVISIONAL_COST_BPS)
    {
        return Err(Piv1Error::ReserveCostExceeded);
    }
    Ok(q)
}

/// Immutable receipt arithmetic, independent of future new-round cost policy.
pub(crate) fn derive_receipt(
    historical: u64,
    total: u64,
    supply: u64,
    shortfall: u64,
    fee: RawFee,
) -> Piv1Result<Quote> {
    if fee.numerator > fee.denominator {
        return Err(Piv1Error::InvalidCustodyObservation);
    }
    let spent = largest_safe_input(historical, total, supply, shortfall)?;
    let debit = exact_book_debit(historical, spent, total, supply)?;
    let ratio = Ratio { total, supply, fee };
    let fee_units = ratio.fee(spent)?;
    let burned_units = spent
        .checked_sub(fee_units)
        .ok_or(Piv1Error::ArithmeticOverflow)?;
    let output = ratio.book(burned_units)?;
    if output == 0 {
        return Err(Piv1Error::ReserveCostExceeded);
    }
    // SPL's integer result is deterministic within this instruction. Require
    // that exact output in the protected CPI and in its measured receipt.
    Ok(Quote {
        fee_units,
        burned_units,
        receipt: SwapReceipt {
            spent_units: spent,
            official_book_debit_lamports: debit,
            actual_native_output_lamports: output,
            minimum_native_output_lamports: output,
        },
    })
}

fn error(e: Piv1Error) -> ProgramError {
    ProgramError::Custom(piv1_error_code(e))
}

pub(crate) fn authenticate(
    a: &[AccountInfo<'_>],
    base: usize,
    protocol: &AuthenticatedJitoIdentity,
) -> ProgramResult {
    for (i, account) in a.iter().enumerate() {
        if account.is_signer
            || account.is_writable != matches!(i, 0 | 1 | 2 | 3 | 5 | 7 | 10 | 14 | 16 | 17)
        {
            return Err(ProgramError::InvalidArgument);
        }
    }
    let authority = &a[base + 8];
    let history = &a[base + 9];
    let stake = &a[base + 10];
    if protocol.pool().sol_withdraw_authority().is_some()
        || authority.key != &protocol.withdraw_authority()
        || authority.owner != &system_program::ID
        || authority.executable
        || !authority.try_borrow_data()?.is_empty()
        || history.key != &sysvar::stake_history::ID
        || history.owner != &sysvar::ID
        || history.executable
        || stake.key != &STAKE_PROGRAM_ID
        || !stake.executable
    {
        return Err(error(Piv1Error::InvalidProgramIdentity));
    }
    Ok(())
}

pub(crate) fn remaining_reserve(
    reserve: &AccountInfo<'_>,
    protocol: &AuthenticatedJitoIdentity,
    rent: &Rent,
    output: u64,
) -> Result<u64, ProgramError> {
    let floor = protocol
        .reserve()
        .rent_exempt_reserve()
        .max(rent_floor(rent, reserve.data_len()).map_err(error)?);
    reserve
        .lamports()
        .checked_sub(output)
        .filter(|remaining| *remaining >= floor)
        .ok_or_else(|| error(Piv1Error::ReserveLiquidityUnavailable))
}

/// SPL Stake Pool 2.0.3, WithdrawSolWithSlippage. The caller supplies neither
/// the amount, the slippage nor the beneficiary. Only the PIV PDA signs.
pub(crate) fn instruction(
    a: &[AccountInfo<'_>],
    base: usize,
    quote: Quote,
) -> (Instruction, [usize; 13]) {
    let slots = [
        14,
        base + 8,
        9,
        7,
        16,
        5,
        17,
        10,
        base + 7,
        base + 9,
        base + 10,
        12,
        13,
    ];
    let key = |slot: usize| -> Pubkey { *a[slot].key };
    let mut data = Vec::with_capacity(17);
    data.push(26);
    data.extend_from_slice(&quote.receipt.spent_units.to_le_bytes());
    data.extend_from_slice(&quote.receipt.minimum_native_output_lamports.to_le_bytes());
    let accounts = slots[..12]
        .iter()
        .map(|&slot| {
            if matches!(slot, 14 | 7 | 16 | 5 | 17 | 10) {
                AccountMeta::new(key(slot), false)
            } else {
                AccountMeta::new_readonly(key(slot), slot == 9)
            }
        })
        .collect();
    (
        Instruction {
            program_id: key(13),
            accounts,
            data,
        },
        slots,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cost_includes_fee_and_both_integer_roundings() {
        let (held, total, supply) = (111804320, 4475028630821, 3335403244837);
        let fee = RawFee {
            numerator: 1,
            denominator: 1000,
        };
        for (gap, units, fee_units, debit, received) in
            [(4113, 3066, 4, 4113, 4108), (1000, 745, 1, 999, 998)]
        {
            let q = quote(held, total, supply, gap, fee).unwrap();
            assert_eq!(
                (
                    q.receipt.spent_units,
                    q.fee_units,
                    q.receipt.official_book_debit_lamports,
                    q.receipt.actual_native_output_lamports
                ),
                (units, fee_units, debit, received)
            );
        }
        assert!(matches!(
            quote(held, total, supply, 100, fee),
            Err(Piv1Error::ReserveCostExceeded)
        ));
        assert!(matches!(
            quote(
                held,
                total,
                supply,
                4113,
                RawFee {
                    numerator: 16,
                    denominator: 10000
                }
            ),
            Err(Piv1Error::ReserveCostExceeded)
        ));
    }
}

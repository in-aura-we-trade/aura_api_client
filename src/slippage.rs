//! Program-scoped slippage errors. Codes come from the checked-in DEX IDLs
//! in onchain_programs_common/idls; identical Anchor codes are NOT global.
use solana_address::{Address, address};

pub const MESSAGE: &str = "Slippage exceeded";

const DLMM_PRO: Address = address!("dPro1D5wiqnGMH8vMDG23jh35btTHoWdyqXjqkqxe8n");

/// DLMM Pro failures with distinct recovery paths. In particular, raising
/// slippage or immediately resending cannot bypass the circuit breaker.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DlmmProFailure {
    NothingFilled,
    ActionDisabled,
    PoolAuthorityMustBeReadOnly,
    UnexpectedCircuitBreakerState,
}

pub fn dlmm_pro_failure(program: &Address, code: u32) -> Option<DlmmProFailure> {
    if *program != DLMM_PRO {
        return None;
    }
    Some(match code {
        6051 => DlmmProFailure::NothingFilled,
        6053 => DlmmProFailure::ActionDisabled,
        6054 => DlmmProFailure::PoolAuthorityMustBeReadOnly,
        6055 => DlmmProFailure::UnexpectedCircuitBreakerState,
        _ => return None,
    })
}

pub const SLIPPAGE_ERRORS: &[(Address, &[u32])] = &[
    (crate::consts::AURA_PROGRAM, &[0]),
    (
        address!("6EF8rrecthR5Dkzon8Nwu78hRvfCKubJ14M5uBEwF6P"),
        &[6002, 6003, 6042],
    ),
    (address!("pAMMBay6oceH9fJKBRHGP5D4bD4sWpmSwMn52FMfXEA"), &[6004, 6040]),
    (address!("675kPX9MHTjS2zt1qfr1NYHuzeLXfQM9H24wFSUt1Mp8"), &[30]),
    (address!("CPMMoo8L3F4NbTegBCKVNunggL7H1ZpdTHKxQB5qKP1C"), &[6005]),
    (
        address!("CAMMCzo5YL8w4VFF8KVHrK22GGUsp5VTaW7grrKgrWqK"),
        &[6017, 6018, 6019],
    ),
    (address!("LanMV9sAd7wArD4vJFi2qDdfnVhFxYSUg6eADduJ3uj"), &[6004]),
    (address!("LBUZKhRxPF3XUpBCjp4YzTKgLccjZhTSDM9YuVaPwxo"), &[6003, 6004]),
    (DLMM_PRO, &[6019]),
    (address!("dbcij3LWUppWqq96dh6gJWwBifmcGfLSB5D4DuSMaqN"), &[6002]),
    (address!("cpamdpZCGKUy5JxQXB4dcpGPiikHawvSWAd6mEn1sGG"), &[6002]),
    (address!("Eo7WjKq67rjJQSZxS6z3YkapzY3eMj6Xy8X5EQVn5UaB"), &[6004]),
    (
        address!("whirLbMiicVdio4qvUfM5KAg6Ct8VwpYzGff3uctyCc"),
        &[6036, 6037, 6069],
    ),
    (
        address!("HpNfyc2Saw7RKkQd8nEL4khUcuPhQ7WwY1B2qjx8jxFq"),
        &[6021, 6022, 6023],
    ),
];

pub fn is_slippage(program: &Address, code: u32) -> bool {
    SLIPPAGE_ERRORS.iter().any(|(id, codes)| id == program && codes.contains(&code))
}

pub fn cpi_slippage_program<'a>(code: u32, programs: impl Iterator<Item = &'a Address>) -> Option<Address> {
    cpi_failure_program(code, programs).filter(|program| is_slippage(program, code))
}

/// Resolve a propagated Aura error from the final direct CPI subtree.
/// Pass borrowed addresses or fallible account lookups. A missing key
/// or an unknown nested program makes the failure ambiguous.
pub fn cpi_failure_program<'a, T: Into<Option<&'a Address>>>(
    code: u32,
    mut programs: impl Iterator<Item = T>,
) -> Option<Address> {
    let program = *programs.next()?.into()?;
    if program == crate::consts::AURA_PROGRAM
        || (!is_slippage(&program, code) && dlmm_pro_failure(&program, code).is_none())
    {
        return None;
    }
    // Standard token, system and memo errors cannot be Anchor 6000+ codes.
    const STANDARD: [Address; 4] = [
        address!("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA"),
        address!("TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb"),
        address!("11111111111111111111111111111111"),
        address!("MemoSq4gqABAXKb96qnH8TysNcWxMyWCqXgDLGmfcHr"),
    ];
    for nested in programs {
        let nested = nested.into()?;
        if *nested != program && (code < 6000 || !STANDARD.contains(nested)) {
            return None;
        }
    }
    Some(program)
}

#[cfg(feature = "api-types")]
impl crate::types::TransactionErrorWithAccount {
    pub fn dlmm_pro_failure(&self) -> Option<DlmmProFailure> {
        use solana_instruction_error::InstructionError;
        use solana_transaction_error::TransactionError;
        match &self.err {
            TransactionError::InstructionError(_, InstructionError::Custom(code)) => {
                dlmm_pro_failure(self.account.as_ref()?, *code)
            }
            _ => None,
        }
    }

    pub fn is_slippage(&self) -> bool {
        use solana_instruction_error::InstructionError;
        use solana_transaction_error::TransactionError;
        match (&self.account, &self.err) {
            (Some(program), TransactionError::InstructionError(_, InstructionError::Custom(code))) => {
                is_slippage(program, *code)
            }
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_are_scoped_to_the_program() {
        for (program, codes) in SLIPPAGE_ERRORS {
            for code in *codes {
                assert!(is_slippage(program, *code));
                assert!(!is_slippage(&Address::new_from_array([99; 32]), *code));
            }
            assert!(!is_slippage(program, 9999));
        }
        let launchlab = SLIPPAGE_ERRORS[6].0;
        assert!(!is_slippage(&launchlab, 6002));
        assert!(!is_slippage(&crate::consts::AURA_PROGRAM, 6002));
    }

    #[test]
    fn dlmm_pro_failures_are_program_specific_and_separate_from_slippage() {
        let other = Address::new_from_array([3; 32]);
        assert_eq!(cpi_failure_program(6053, [DLMM_PRO].iter()), Some(DLMM_PRO));
        assert_eq!(cpi_failure_program(6053, [DLMM_PRO, other].iter()), None);
        assert_eq!(cpi_failure_program(6053, [None, Some(&DLMM_PRO)].into_iter()), None);
        assert_eq!(cpi_failure_program(6053, [Some(&DLMM_PRO), None].into_iter()), None);
        assert_eq!(cpi_slippage_program(6053, [DLMM_PRO].iter()), None);
        assert_eq!(cpi_slippage_program(6019, [DLMM_PRO].iter()), Some(DLMM_PRO));
        for (code, kind) in [
            (6051, DlmmProFailure::NothingFilled),
            (6053, DlmmProFailure::ActionDisabled),
            (6054, DlmmProFailure::PoolAuthorityMustBeReadOnly),
            (6055, DlmmProFailure::UnexpectedCircuitBreakerState),
        ] {
            assert_eq!(dlmm_pro_failure(&DLMM_PRO, code), Some(kind));
            assert_eq!(dlmm_pro_failure(&other, code), None);
            assert!(!is_slippage(&DLMM_PRO, code));
        }
    }

    #[test]
    fn propagated_errors_require_an_unambiguous_final_cpi_subtree() {
        let damm = address!("cpamdpZCGKUy5JxQXB4dcpGPiikHawvSWAd6mEn1sGG");
        let token = address!("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA");
        assert_eq!(cpi_slippage_program(6002, [damm, token, damm].iter()), Some(damm));
        assert_eq!(cpi_slippage_program(6004, [damm].iter()), None);
        assert_eq!(
            cpi_slippage_program(6002, [damm, Address::new_from_array([99; 32])].iter()),
            None
        );
        let amm = SLIPPAGE_ERRORS[3].0;
        assert_eq!(cpi_slippage_program(30, [amm].iter()), Some(amm));
        assert_eq!(cpi_slippage_program(30, [amm, token].iter()), None);
        assert_eq!(cpi_slippage_program(6002, core::iter::empty()), None);
    }
}

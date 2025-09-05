#![cfg_attr(target_os = "solana", no_std)]
use pinocchio::{ProgramResult, SUCCESS, account_info::AccountInfo, msg, no_allocator, nostd_panic_handler, pubkey::Pubkey};

mod entrypoint;

nostd_panic_handler!();
no_allocator!();

middleware_entrypoint!(hot,cold);

#[inline(always)]
pub fn hot(input: *mut u8) -> u64 {
    let num_accounts = unsafe { *input } as u64;
    if num_accounts != 0 {
        return 1
    }
    0
}

#[cold]
#[inline(always)]
pub fn cold(
    _program_id: &Pubkey,
    _accounts: &[AccountInfo],
    _instruction_data: &[u8],
) -> ProgramResult {
    msg!("Hello from my Pinocchio!");
    Ok(())
}

#[cfg(test)]
mod tests {
    use mollusk_svm::{Mollusk, result::Check};
    use solana_sdk::{account::Account, instruction::{AccountMeta, Instruction}, pubkey::Pubkey};

    #[test]
    fn test_cold() {

        let program_id = Pubkey::new_from_array([0x02;32]);

        let admin = Pubkey::new_unique();

        let instruction = Instruction::new_with_bytes(
            program_id,
            &[],
            vec![
                AccountMeta::new(admin, true),
            ]
        );

        let mollusk = Mollusk::new(&program_id, "target/deploy/pinocchio_middleware_entrypoint");

        let result = mollusk.process_and_validate_instruction(
            &instruction,
            &[
                (
                    admin,
                    Account::new(1_000_000_000, 0, &Pubkey::default())
                ),
            ],
            &[Check::success()]
        );
        assert!(!result.program_result.is_err());
    }

    #[test]
    fn test_hot() {

        let program_id = Pubkey::new_from_array([0x02;32]);

        let admin = Pubkey::new_unique();

        let instruction = Instruction::new_with_bytes(
            program_id,
            &[],
            vec![]
        );

        let mollusk = Mollusk::new(&program_id, "target/deploy/pinocchio_middleware_entrypoint");

        let result = mollusk.process_and_validate_instruction(
            &instruction,
            &[
                (
                    admin,
                    Account::new(1_000_000_000, 0, &Pubkey::default())
                ),
            ],
            &[Check::success()]
        );
        assert!(!result.program_result.is_err());
    }
}
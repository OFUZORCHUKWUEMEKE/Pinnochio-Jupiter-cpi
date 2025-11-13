use pinocchio::{
    account_info::AccountInfo, msg, program_error::ProgramError, pubkey::Pubkey, ProgramResult,
};
// use pinocchio_token::instructions::
use core::mem::size_of;

use crate::constants::*;
use crate::instruction::parse_swap_instruction;

pub fn process_swap(accounts: &[AccountInfo], data: &[u8]) -> ProgramResult {
    let (swap_data, amount, slippage_bps) = parse_swap_instruction(data)?;
    Ok(())
}

struct SwapAccounts<'a> {
    payer: &'a AccountInfo<'a>,
    protocol_authority: &'a AccountInfo<'a>,
    input_mint: &'a AccountInfo<'a>,
    input_vault: &'a AccountInfo<'a>,
    output_mint: &'a AccountInfo<'a>,
    output_vault: &'a AccountInfo<'a>,
    system_program: &'a AccountInfo<'a>,
    token_program: &'a AccountInfo<'a>,
    associated_token_program: &'a AccountInfo<'a>,
    event_authority: &'a AccountInfo<'a>,
    jupiter_program: &'a AccountInfo<'a>,
    remaining_accounts: &'a [AccountInfo<'a>],
}

impl <'a> for SwapAccounts<'a>{
    fn try_from(accounts: &'a [AccountInfo<'a>]) -> Result<Self, ProgramError> {
        
    }
}

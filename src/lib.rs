#![no_std]
#![allow(unexpected_cfgs)]

use pinocchio::{
    account_info::AccountInfo, entrypoint, program_error::ProgramError, pubkey::Pubkey,
    ProgramResult,
};
pub mod processor;
pub mod constants;
pub mod instruction;
pub mod jupiter;


pinocchio_pubkey::declare_id!("Dxcqa3gUhKiX4KapTge7e1CTcUieScKh3AzB39EfAdDL");

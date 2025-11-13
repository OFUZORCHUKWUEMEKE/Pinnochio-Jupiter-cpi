use pinocchio::pubkey::Pubkey;

/// This program's ID
pub const PROGRAM_ID: Pubkey = pinocchio_pubkey::pubkey!("69UrJE5DXx8u5M6vLPfxX1hFaosGs5JtamCvEJQByB1p");

/// Jupiter program ID
pub const JUPITER_PROGRAM_ID: Pubkey = pinocchio_pubkey::pubkey!("JUP6LkbZbjS1jKKwapdHNy74zcZ3tLUZoi5QNyVTaV4");

/// Jupiter event authority
pub const JUPITER_EVENT_AUTHORITY: Pubkey = pinocchio_pubkey::pubkey!("D8cy77BBepLMngZx6ZukaTff5hCt1HrWyKk3Hnd9oitf");

/// PDA seed for protocol authority
pub const PROTOCOL_AUTHORITY_SEED: &[u8] = b"protocol_authority";

// Jupiter instruction discriminators
pub const EXACT_OUT_ROUTE_DISCRIMINATOR: [u8; 8] = [208, 51, 239, 151, 123, 43, 237, 92];
pub const ROUTE_DISCRIMINATOR: [u8; 8] = [229, 23, 203, 151, 122, 227, 173, 42];
pub const SHARED_ACCOUNTS_EXACT_OUT_ROUTE_DISCRIMINATOR: [u8; 8] = [176, 209, 105, 168, 154, 125, 69, 62];
pub const SHARED_ACCOUNTS_ROUTE_DISCRIMINATOR: [u8; 8] = [193, 32, 155, 51, 65, 214, 156, 129];
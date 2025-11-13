use bytemuck::{try_from_bytes, Pod, Zeroable};
use pinocchio::program_error::ProgramError;

#[repr(C, packed)]
#[derive(Copy, Clone, Pod, Zeroable)]
pub struct SwapParams {
    pub amount: u64,
    pub slippage_bps: u16,
}

pub fn parse_swap_instruction(data: &[u8]) -> Result<(&[u8], u64, u16), ProgramError> {
    if data.len() < 14 {
        return Err(ProgramError::InvalidInstructionData);
    }

    let swap_data_len = u32::from_le_bytes(
        data[..4]
            .try_into()
            .map_err(|_| ProgramError::InvalidInstructionData)?,
    ) as usize;

    let required_len = 4 + swap_data_len + 10;
    if data.len() != required_len {
        return Err(ProgramError::InvalidInstructionData);
    }

    let swap_data = &data[4..4 + swap_data_len];

    let fixed_offset = 4 + swap_data_len;

    let fixed_params = try_from_bytes::<SwapParams>(&data[fixed_offset..fixed_offset + 10])
        .map_err(|_| ProgramError::InvalidInstructionData)?;

    Ok((swap_data, fixed_params.amount, fixed_params.slippage_bps))
}

mod attest_token;
pub use attest_token::*;

mod complete_transfer;
pub use complete_transfer::*;

mod complete_transfer_with_payload;
pub use complete_transfer_with_payload::*;

mod create_or_update_wrapped;
pub use create_or_update_wrapped::*;

mod governance;
pub use governance::*;

mod initialize;
pub use initialize::*;

mod transfer_tokens;
pub use transfer_tokens::*;

mod transfer_tokens_with_payload;
pub use transfer_tokens_with_payload::*;

use anchor_lang::prelude::*;
use core_bridge_program::sdk::legacy::ProcessLegacyInstruction;

use super::instruction::LegacyInstruction;

pub fn process_legacy_instruction<'a>(
    program_id: &Pubkey,
    account_infos: &'a [AccountInfo<'a>],
    mut ix_data: &[u8],
) -> Result<()> {
    // TODO: This may not be necessary. Double-check in integration test.
    require!(
        *program_id == crate::ID,
        ErrorCode::DeclaredProgramIdMismatch
    );

    // Deserialize instruction data. The data should match the instruction
    // enum. Otherwise, we bail out.
    match LegacyInstruction::deserialize(&mut ix_data)? {
        LegacyInstruction::Initialize => {
            Initialize::process_instruction(program_id, account_infos, ix_data, InitializeBumps::default())
        }
        LegacyInstruction::AttestToken => {
            AttestToken::process_instruction(program_id, account_infos, ix_data, AttestTokenBumps::default())
        }
        LegacyInstruction::CompleteTransferNative => {
            CompleteTransferNative::process_instruction(program_id, account_infos, ix_data, CompleteTransferNativeBumps::default())
        }
        LegacyInstruction::CompleteTransferWrapped => {
            CompleteTransferWrapped::process_instruction(program_id, account_infos, ix_data, CompleteTransferWrappedBumps::default())
        }
        LegacyInstruction::TransferTokensWrapped => {
            TransferTokensWrapped::process_instruction(program_id, account_infos, ix_data, TransferTokensWrappedBumps::default())
        }
        LegacyInstruction::TransferTokensNative => {
            TransferTokensNative::process_instruction(program_id, account_infos, ix_data, TransferTokensNativeBumps::default())
        }
        LegacyInstruction::RegisterChain => err!(ErrorCode::Deprecated),
        LegacyInstruction::CreateOrUpdateWrapped => {
            CreateOrUpdateWrapped::process_instruction(program_id, account_infos, ix_data, CreateOrUpdateWrappedBumps::default())
        }
        LegacyInstruction::UpgradeContract => {
            UpgradeContract::process_instruction(program_id, account_infos, ix_data, UpgradeContractBumps::default())
        }
        LegacyInstruction::CompleteTransferWithPayloadNative => {
            CompleteTransferWithPayloadNative::process_instruction(
                program_id,
                account_infos,
                ix_data,
                CompleteTransferWithPayloadNativeBumps::default(),
            )
        }
        LegacyInstruction::CompleteTransferWithPayloadWrapped => {
            CompleteTransferWithPayloadWrapped::process_instruction(
                program_id,
                account_infos,
                ix_data,
                CompleteTransferWithPayloadWrappedBumps::default(),
            )
        }
        LegacyInstruction::TransferTokensWithPayloadWrapped => {
            TransferTokensWithPayloadWrapped::process_instruction(
                program_id,
                account_infos,
                ix_data,
                TransferTokensWithPayloadWrappedBumps::default(),
            )
        }
        LegacyInstruction::TransferTokensWithPayloadNative => {
            TransferTokensWithPayloadNative::process_instruction(program_id, account_infos, ix_data, TransferTokensWithPayloadNativeBumps::default())
        }
    }
}

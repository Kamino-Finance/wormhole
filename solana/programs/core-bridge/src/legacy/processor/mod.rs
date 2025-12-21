mod governance;
pub use governance::*;

mod initialize;
pub use initialize::*;

mod post_message;
pub use post_message::*;

mod post_vaa;
pub use post_vaa::*;

mod verify_signatures;
pub use verify_signatures::*;

use crate::legacy::utils::ProcessLegacyInstruction;
use anchor_lang::prelude::*;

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
        LegacyInstruction::PostMessage => {
            PostMessage::process_instruction(program_id, account_infos, ix_data, PostMessageBumps::default())
        }
        LegacyInstruction::PostVaa => {
            PostVaa::process_instruction(program_id, account_infos, ix_data, PostVaaBumps::default())
        }
        LegacyInstruction::SetMessageFee => {
            SetMessageFee::process_instruction(program_id, account_infos, ix_data, SetMessageFeeBumps::default())
        }
        LegacyInstruction::TransferFees => {
            TransferFees::process_instruction(program_id, account_infos, ix_data, TransferFeesBumps::default())
        }
        LegacyInstruction::UpgradeContract => {
            UpgradeContract::process_instruction(program_id, account_infos, ix_data, UpgradeContractBumps::default())
        }
        LegacyInstruction::GuardianSetUpdate => {
            GuardianSetUpdate::process_instruction(program_id, account_infos, ix_data, GuardianSetUpdateBumps::default())
        }
        LegacyInstruction::VerifySignatures => {
            VerifySignatures::process_instruction(program_id, account_infos, ix_data, VerifySignaturesBumps::default())
        }
        LegacyInstruction::PostMessageUnreliable => {
            PostMessageUnreliable::process_instruction(program_id, account_infos, ix_data, PostMessageUnreliableBumps::default())
        }
    }
}

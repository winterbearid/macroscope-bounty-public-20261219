// Candle Clash — Anchor program for MagicBlock Solana Blitz v11.
// Aligned 15 Dec 2026 to official magicblock-engine-examples (counter,
// roll-dice, session-keys): anchor-lang 1.0.2, ephemeral-rollups-sdk 0.16.2
// (anchor+vrf), session-keys 3.1.1.
//
// Design: one Round PDA per player is delegated to an Ephemeral Rollup so
// picks settle instantly at zero fee; a session key signs picks (one wallet
// approval at duel start, zero popups per candle); the streak chest is
// decided by a MagicBlock VRF callback; final score commits back to Solana
// base layer on undelegate.
use anchor_lang::prelude::*;
use ephemeral_rollups_sdk::anchor::{commit, delegate, ephemeral, vrf, vrf_callback};
use ephemeral_rollups_sdk::cpi::DelegateConfig;
use ephemeral_rollups_sdk::ephem::MagicIntentBundleBuilder;
use ephemeral_rollups_sdk::vrf::{
    self,
    instructions::{create_request_scoped_randomness_ix, RequestRandomnessParams},
    types::SerializableAccountMeta,
};
use session_keys::{session_auth_or, Session, SessionError, SessionTokenV2};

declare_id!("CcLasH1111111111111111111111111111111111111"); // TODO: anchor keys sync after first build

pub const ROUND_SEED: &[u8] = b"round";
pub const CANDLES_PER_DUEL: u8 = 10;
pub const BASE_POINTS: u32 = 100;
pub const STREAK_STEP: u32 = 25;
pub const CHEST_POINTS: u32 = 150;

#[ephemeral]
#[program]
pub mod candle_clash {
    use super::*;

    pub fn create_round(ctx: Context<CreateRound>, duel_id: u64) -> Result<()> {
        let r = &mut ctx.accounts.round;
        r.player = ctx.accounts.player.key();
        r.duel_id = duel_id;
        r.candle = 0;
        r.pending_pick = 0;
        r.streak = 0;
        r.chests = 0;
        r.score = 0;
        r.state = RoundState::Open as u8;
        Ok(())
    }

    /// Delegate the round PDA to the Ephemeral Rollup (base-layer tx).
    pub fn delegate_round(ctx: Context<DelegateRound>) -> Result<()> {
        let authority = {
            let data = ctx.accounts.pda.try_borrow_data()?;
            Round::try_deserialize(&mut &data[..])?.player
        };
        let session_ok = ctx
            .accounts
            .session_token
            .as_ref()
            .map(|t| t.authority == authority)
            .unwrap_or(false);
        require!(
            authority == ctx.accounts.payer.key() || session_ok,
            SessionError::InvalidToken
        );
        ctx.accounts.delegate_pda(
            &ctx.accounts.payer,
            &[ROUND_SEED, authority.as_ref()],
            DelegateConfig {
                validator: ctx.remaining_accounts.first().map(|acc| acc.key()),
                ..Default::default()
            },
        )?;
        Ok(())
    }

    /// Record a GREEN(+1)/RED(-1) pick inside the ER. Session-key signed.
    #[session_auth_or(
        ctx.accounts.round.player.key() == ctx.accounts.payer.key(),
        SessionError::InvalidToken
    )]
    pub fn pick(ctx: Context<Pick>, dir: i8) -> Result<()> {
        require!(dir == 1 || dir == -1, ClashError::BadDirection);
        let r = &mut ctx.accounts.round;
        require!(r.state == RoundState::Open as u8, ClashError::RoundClosed);
        r.pending_pick = dir;
        Ok(())
    }

    /// Settle one candle inside the ER against the close direction.
    #[session_auth_or(
        ctx.accounts.round.player.key() == ctx.accounts.payer.key(),
        SessionError::InvalidToken
    )]
    pub fn settle_candle(ctx: Context<Pick>, close_dir: i8) -> Result<()> {
        let r = &mut ctx.accounts.round;
        require!(r.candle < CANDLES_PER_DUEL, ClashError::RoundClosed);
        if r.pending_pick != 0 && r.pending_pick == close_dir {
            r.score += BASE_POINTS + (r.streak as u32) * STREAK_STEP;
            r.streak += 1;
        } else {
            r.streak = 0;
        }
        r.pending_pick = 0;
        r.candle += 1;
        if r.candle >= CANDLES_PER_DUEL {
            r.state = RoundState::Finished as u8;
        }
        Ok(())
    }

    /// Request VRF randomness for the streak chest (inside ER queue).
    pub fn request_chest(ctx: Context<RequestChest>, client_seed: u8) -> Result<()> {
        let ix = create_request_scoped_randomness_ix(RequestRandomnessParams {
            payer: ctx.accounts.payer.key(),
            oracle_queue: ctx.accounts.oracle_queue.key(),
            callback_program_id: ID,
            callback_discriminator: instruction::ChestCallback::DISCRIMINATOR.to_vec(),
            caller_seed: [client_seed; 32],
            accounts_metas: Some(vec![SerializableAccountMeta {
                pubkey: ctx.accounts.round.key(),
                is_signer: false,
                is_writable: true,
            }]),
            callback_args: Some(vec![client_seed]),
            ..Default::default()
        });
        ctx.accounts
            .invoke_signed_vrf(&ctx.accounts.payer.to_account_info(), &ix)?;
        Ok(())
    }

    /// VRF callback: chest pays out on a verifiable roll (no rigging).
    pub fn chest_callback(
        ctx: Context<ChestCallback>,
        randomness: [u8; 32],
        _client_seed: u8,
    ) -> Result<()> {
        let roll = vrf::rnd::random_u8_with_range(&randomness, 0, 99);
        if roll < 70 {
            ctx.accounts.round.score += CHEST_POINTS;
            ctx.accounts.round.chests += 1;
        }
        Ok(())
    }

    /// Commit final score to base layer and undelegate.
    #[session_auth_or(
        ctx.accounts.round.player.key() == ctx.accounts.payer.key(),
        SessionError::InvalidToken
    )]
    pub fn finish_and_commit(ctx: Context<CommitRound>) -> Result<()> {
        ctx.accounts.round.exit(&crate::ID)?;
        MagicIntentBundleBuilder::new(
            ctx.accounts.payer.to_account_info(),
            ctx.accounts.magic_context.to_account_info(),
            ctx.accounts.magic_program.to_account_info(),
        )
        .commit_and_undelegate(&[ctx.accounts.round.to_account_info()])
        .build_and_invoke()?;
        Ok(())
    }
}

#[account]
pub struct Round {
    pub player: Pubkey,
    pub duel_id: u64,
    pub candle: u8,
    pub pending_pick: i8,
    pub streak: u8,
    pub chests: u8,
    pub score: u32,
    pub state: u8,
}
impl Round {
    pub const LEN: usize = 8 + 32 + 8 + 1 + 1 + 1 + 1 + 4 + 1;
}

#[repr(u8)]
pub enum RoundState {
    Open = 0,
    Finished = 1,
}

#[derive(Accounts)]
pub struct CreateRound<'info> {
    #[account(mut)]
    pub player: Signer<'info>,
    #[account(init_if_needed, payer = player, space = Round::LEN,
        seeds = [ROUND_SEED, player.key().as_ref()], bump)]
    pub round: Account<'info, Round>,
    pub system_program: Program<'info, System>,
}

#[delegate]
#[derive(Accounts)]
pub struct DelegateRound<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    /// CHECK: round PDA, deserialized in handler; UncheckedAccount avoids
    /// Anchor re-serializing stale data after ownership transfer.
    #[account(mut, del)]
    pub pda: UncheckedAccount<'info>,
    /// CHECK: validated in handler against round.player.
    pub session_token: Option<Account<'info, SessionTokenV2>>,
}

#[derive(Accounts, Session)]
pub struct Pick<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    #[account(mut, seeds = [ROUND_SEED, round.player.key().as_ref()], bump)]
    pub round: Account<'info, Round>,
    #[session(signer = payer, authority = round.player.key())]
    pub session_token: Option<Account<'info, SessionTokenV2>>,
}

#[vrf]
#[derive(Accounts)]
pub struct RequestChest<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    #[account(mut, seeds = [ROUND_SEED, round.player.key().as_ref()], bump)]
    pub round: Account<'info, Round>,
    /// CHECK: MagicBlock VRF oracle queue (ephemeral queue inside ER).
    #[account(mut, constraint =
        oracle_queue.key() == vrf::consts::DEFAULT_EPHEMERAL_QUEUE ||
        oracle_queue.key() == vrf::consts::DEFAULT_QUEUE ||
        oracle_queue.key() == vrf::consts::DEFAULT_TEST_QUEUE)]
    pub oracle_queue: UncheckedAccount<'info>,
}

#[vrf_callback]
#[derive(Accounts)]
pub struct ChestCallback<'info> {
    #[account(mut)]
    pub round: Account<'info, Round>,
}

#[commit]
#[derive(Accounts, Session)]
pub struct CommitRound<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    #[account(mut, seeds = [ROUND_SEED, round.player.key().as_ref()], bump)]
    pub round: Account<'info, Round>,
    #[session(signer = payer, authority = round.player.key())]
    pub session_token: Option<Account<'info, SessionTokenV2>>,
}

#[error_code]
pub enum ClashError {
    #[msg("Direction must be +1 (green) or -1 (red)")]
    BadDirection,
    #[msg("Round is closed")]
    RoundClosed,
}

// Candle Clash — MagicBlock client wiring (devnet first, free-only).
// Endpoints per docs.magicblock.gg Anchor example:
//   ER devnet: https://devnet.magicblock.app
// Install: npm i @solana/web3.js @coral-xyz/anchor @magicblock-labs/ephemeral-rollups-sdk@0.16.2
//          @magicblock-labs/gum-sdk (session keys)
import { Connection, PublicKey, Keypair } from '@solana/web3.js';

export const BASE_RPC = 'https://api.devnet.solana.com';
export const ER_RPC = 'https://devnet.magicblock.app';
export const PROGRAM_ID = new PublicKey('CcLasH1111111111111111111111111111111111111'); // TODO after anchor keys sync + deploy
export const DELEGATION_PROGRAM_ID = new PublicKey('DELeGGvXpWV2fqJUhqcF5ZSYMS4JTLjteaAMARRSaeSh');

export const baseConnection = () => new Connection(BASE_RPC, 'confirmed');
export const erConnection = () => new Connection(ER_RPC, 'confirmed');

export const roundPda = (player: PublicKey) =>
  PublicKey.findProgramAddressSync([Buffer.from('round'), player.toBuffer()], PROGRAM_ID)[0];

// Duel flow (each step = one Anchor instruction in programs/candle-clash):
//  1. create_round(duelId)            base layer
//  2. create session key (gum-sdk)    one wallet approval, then zero popups
//  3. delegate_round                  base layer -> Round PDA to ER
//  4. pick(+1|-1) / settle_candle     ER, session-key signed, zero fee
//  5. request_chest(seed)             ER VRF queue -> chest_callback
//  6. finish_and_commit               ER -> score committed to base layer
export interface DuelSession { player: PublicKey; sessionKey: Keypair; round: PublicKey }
export function newSession(player: PublicKey): DuelSession {
  return { player, sessionKey: Keypair.generate(), round: roundPda(player) };
}

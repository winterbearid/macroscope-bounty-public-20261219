# MagicBlock Solana Blitz v11 — submission draft (build.magicblock.app, dl 22 Dec 18:00 WITA)

**Project:** Candle Clash ⚔️🕯️
**Tagline:** 60-second green/red candle prediction duels — trading as a game, settled instantly on an Ephemeral Rollup.
**Theme fit:** Play the Market: Entertainment Finance
**Repo:** (push ~/workspace/magicblock first) https://github.com/ervaliandi/candle-clash ← suggested name
**Demo:** candle-clash/index.html (static serve) + demo video <3 min (script below)

## Description (paste)
Candle Clash turns the most addictive mechanic in trading — "next candle,
green or red?" — into a 60-second duel. Ten candles, six seconds each. Lock
GREEN or RED before the candle closes, build a streak, and three straight
wins open the chest. You play against a trend-reading bot (PvP next), so
momentum reading beats guessing.

MagicBlock stack, three pieces: (1) Ephemeral Rollups — one Round PDA per
duel is delegated to an ER, so every pick/settle is instant and zero-fee, and
the final score commits back to Solana; (2) VRF — the streak chest roll is a
MagicBlock VRF callback, verifiable and un-riggable; (3) Session keys — one
approval at duel start, zero wallet popups per candle. That's exactly the
real-time, fee-free loop entertainment finance needs and base-layer Solana
alone can't give.

## Demo video script (<3 min)
0:00 Hook: "Next candle — green or red? You have 6 seconds." Start duel.
0:10 Play 3-4 candles live, call streak/chest. 0:50 Show chest opening.
1:10 Architecture slide: delegate → ER picks (zero fee) → VRF chest → commit.
1:50 Code tour: lib.rs instructions + game.js logic + tests passing.
2:30 Close: "Candle Clash. Play the market." + repo/demo links.

## Remaining before submit (parent/browser + toolchain)
1. Luma registration (MagicBlock calendar) — browser/login.
2. Install Anchor+Solana toolchain, `anchor build`, fix compile errors, devnet deploy (faucet SOL, free), replace program ID, wire TS client session keys.
3. Push public GitHub repo, record demo video, submit at https://build.magicblock.app/?stage=blitz#submit before 22 Dec 18:00 WITA.

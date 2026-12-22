# Candle Clash ⚔️🕯️

**60-second prediction duels on Solana.** Will the next candle close GREEN or RED?
Lock your pick before the candle closes, build a streak, open the VRF chest, beat the bot.

Built for **MagicBlock Solana Blitz v11 — "Play the Market: Entertainment Finance"**
(build 15–22 Dec 2026, submit by 22 Dec 18:00 WITA, $1,000 USDC pool).

## Play now (browser demo)
```bash
npm start        # or serve this folder with any static server, open index.html
npm test         # pure-logic tests (scoring, streak, chest, full duel)
```
10 candles × 6 seconds = one duel. Correct pick = 100 pts + 25/streak.
Three straight wins open the chest (+150). The bot follows trend momentum —
watch the chart, don't just guess.

## MagicBlock stack (how the on-chain version works)
- **Ephemeral Rollups** — one `Round` PDA per duel is delegated to an ER;
  picks/settles run instant + zero-fee inside the rollup, final score commits
  back to Solana on undelegate. (`programs/candle-clash/src/lib.rs`)
- **VRF** — the streak chest is decided by a MagicBlock VRF callback, so the
  bonus roll is verifiable and cannot be rigged by player or house.
- **Session keys** — one approval at duel start; the session key signs every
  pick, so there are zero wallet popups mid-game.

## Honest status (15 Dec 2026, build day 1)
- ✅ Playable full game (chart, timer, bot, streaks, chest, best score) + tests passing
- ✅ Anchor program written (`create_round / delegate / pick / settle / VRF chest / commit`)
- ⏳ Not yet compiled/deployed — needs Anchor toolchain + devnet deploy this build week,
  then TS client wiring (`src/magicblock-client.ts`) and demo video before 22 Dec 18:00 WITA.

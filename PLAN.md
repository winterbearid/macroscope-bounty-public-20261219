# MagicBlock Solana Blitz v11 — Prep

## Rules (verified 13 Dec 2026)
- Theme: **Play the Market: Entertainment Finance**
- Build: **15–22 Dec 2026**, submit by **22 Dec 18:00 WITA** (Luma: 2026-12-15T18:00+08 to 2026-12-22T18:00+08)
- Prize pool **$1,000 USDC**: 1st $500 / 2nd $250 / 3rd $150 / Wizardio's Choice $100
- Requirement: build with anything in MagicBlock stack (Ephemeral Rollups, Private ER, VRF, session keys, cranks, oracles). Zero-fee txs.
- Register: Luma event (MagicBlock calendar) + submit at https://build.magicblock.app/?stage=blitz#submit
- Docs: docs.magicblock.gg
- Free entry. Solo/small team OK. Online/global.

## Idea: Candle Clash ⚔️🕯️
60-second prediction duels: two players stake play-points on whether the next
candle closes green or red. Real-time rounds on Ephemeral Rollup (zero-fee,
instant), VRF decides tie-break bonus chest, session keys = no wallet popups
mid-game. Entertainment finance: trading mechanic as a game, leaderboard,
streaks, rematch button.

Why it fits: uses ER (real-time state) + VRF (bonus) + session keys —
three stack pieces, demoable in 60 seconds, fun first, finance second.

## Scaffold
- `candle-clash/index.html` — playable demo vs bot (candle sim, streaks, chest)
- Build week: wire Anchor program (delegate round account to ER), VRF callback, session keys.

## Checklist 15 Dec
1. Register Luma, join builders Telegram.
2. Anchor program: create_round / predict / settle, delegate to ER.
3. Frontend: wallet connect + session key, live round state.
4. Demo video <3 min, submit build.magicblock.app before 22 Dec 18:00 WITA.

## Update 15 Dec 2026 09:08 WITA (verified live)
- Luma: https://luma.com/9psgd8hp — 15 Dec 18:00 to 22 Dec 18:00 GMT+8, online, free.
  Registration BLOCKED: Cloudflare Turnstile loop; form filled SUPRIADI A / supriadiarifin01@gmail.com.
  User step: open Luma link, complete "Verify you are human" / sign in Google, Register.
- Submit: https://build.magicblock.app/?stage=blitz#submit — login is TELEGRAM REQUIRED
  (wallet optional), no GitHub/Google. User step: Log in with Telegram, confirm in app.
  Form: 4 steps Purpose/About you/Proof of Work/Boost; fields visible only after login.
- Theme on page: "Play the Market" (Entertainment Finance was V10). Prize $1,000 confirmed.
- Eligibility: must integrate MagicBlock Ephemeral Rollup or VRF. We do ER+VRF+session keys.
- Build day 1 done: game+tests pass, Anchor program aligned to official examples
  (anchor 1.0.2, SDK 0.16.2), demo.mp4 29s, commit 5e419bc. Toolchain: rust 1.89 +
  solana 4.4.2 installed, anchor 1.0.2 installing (anchor-install.log).
  Next: anchor build -> keys sync -> devnet deploy (faucet) -> GitHub push -> submit.

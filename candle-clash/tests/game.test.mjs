import assert from 'node:assert';
import { createGame, pick, tickPrice, settleCandle, botChoose, winner, CANDLES_PER_DUEL } from '../game.js';
// deterministic rng
const seq = (arr) => { let i = 0; return () => arr[i++ % arr.length]; };
// 1) correct pick scores, streak grows, chest on 3rd straight win
let g = createGame(seq([0.9])); botChoose(g);
for (let c = 0; c < 3; c++) { g.open = 100; g.price = 101; pick(g, 1); const r = settleCandle(g); assert(r.green); }
assert.equal(g.streak, 3); assert.equal(g.chests, 1);
assert.equal(g.you, 100 + 125 + 150 + 150); // base+streak steps + chest
console.log('PASS scoring/streak/chest', g.you);
// 2) wrong pick resets streak, no points
g.open = 100; g.price = 99; pick(g, 1); settleCandle(g);
assert.equal(g.streak, 0); console.log('PASS wrong pick resets streak');
// 3) full duel finishes after 10 candles, winner decided
g = createGame(seq([0.7, 0.3, 0.55, 0.45])); botChoose(g);
for (let c = 0; c < CANDLES_PER_DUEL; c++) { pick(g, 1); for (let t = 0; t < 30; t++) tickPrice(g); settleCandle(g); }
assert.equal(g.phase, 'finished'); assert.equal(g.candles.length, 10);
assert(['you','bot','draw'].includes(winner(g)));
console.log('PASS full 60s duel', { you: g.you, bot: g.bot, winner: winner(g) });
// 4) pick rejected after finish; price never <= 0
assert.equal(pick(g, 1), false);
g = createGame(seq([0.01])); for (let t = 0; t < 5000; t++) tickPrice(g); assert(g.price >= 1);
console.log('PASS guards');
console.log('ALL GAME TESTS PASS');

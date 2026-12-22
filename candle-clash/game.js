// Candle Clash — pure game logic (shared by browser UI + node tests).
// On-chain mapping (MagicBlock): each duel = one delegated Round account on an
// Ephemeral Rollup (zero-fee, instant picks), chest bonus = VRF callback,
// session key signs picks so there are no wallet popups mid-game.
export const CANDLES_PER_DUEL = 10;      // 10 candles x 6s = 60-second duel
export const CANDLE_MS = 6000;
export const BASE_POINTS = 100;
export const STREAK_STEP = 25;
export const CHEST_POINTS = 150;
export const CHEST_STREAK = 3;

export function createGame(rng = Math.random) {
  return {
    rng, price: 100, trend: 0, candle: 1, phase: 'picking', // picking|settled|finished
    you: 0, bot: 0, streak: 0, bestStreak: 0, chests: 0,
    yourPick: null, botPick: null, candles: [], log: [],
    open: 100, high: 100, low: 100,
  };
}
export function botChoose(g) {
  // Bot follows the current trend 60% of the time, else coin-flip.
  const follow = g.rng() < 0.6;
  const dir = g.trend >= 0 ? 1 : -1;
  g.botPick = follow ? dir : (g.rng() < 0.5 ? 1 : -1);
  return g.botPick;
}
export function pick(g, dir) {
  if (g.phase !== 'picking') return false;
  g.yourPick = dir > 0 ? 1 : -1;
  return true;
}
export function tickPrice(g) {
  // Random walk with slowly-shifting trend regime (feels like a real chart).
  if (g.rng() < 0.02) g.trend = (g.rng() - 0.5) * 0.6;
  const move = g.trend + (g.rng() - 0.5) * 1.6;
  g.price = Math.max(1, g.price + move);
  g.high = Math.max(g.high, g.price); g.low = Math.min(g.low, g.price);
  return g.price;
}
export function settleCandle(g) {
  const close = g.price, green = close >= g.open;
  const dir = green ? 1 : -1;
  let gained = 0, chest = false;
  if (g.yourPick === dir) {
    gained = BASE_POINTS + g.streak * STREAK_STEP;
    g.streak += 1; g.bestStreak = Math.max(g.bestStreak, g.streak);
    if (g.streak > 0 && g.streak % CHEST_STREAK === 0) { chest = true; gained += CHEST_POINTS; g.chests += 1; }
    g.you += gained;
  } else { g.streak = 0; }
  if (g.botPick === dir) g.bot += BASE_POINTS;
  g.candles.push({ open: g.open, high: g.high, low: g.low, close, green, yourPick: g.yourPick, botPick: g.botPick, gained, chest });
  g.log.push(`Candle ${g.candle}: ${green ? 'GREEN' : 'RED'} ${g.open.toFixed(2)}→${close.toFixed(2)} · you ${gained ? '+' + gained : '+0'}${chest ? ' 🎁CHEST' : ''} · bot ${g.botPick === dir ? '+100' : '+0'}`);
  if (g.candle >= CANDLES_PER_DUEL) { g.phase = 'finished'; }
  else {
    g.candle += 1; g.open = close; g.high = close; g.low = close;
    g.yourPick = null; botChoose(g);
  }
  return { green, gained, chest, finished: g.phase === 'finished' };
}
export function winner(g) { return g.you > g.bot ? 'you' : g.you < g.bot ? 'bot' : 'draw'; }

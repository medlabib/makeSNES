// Run the built Pages site in a real, clean Chromium browser on desktop and mobile.
import assert from 'node:assert/strict';
import { createServer } from 'node:http';
import { readFile } from 'node:fs/promises';
import { resolve, sep, extname } from 'node:path';
import { chromium } from 'playwright';

const root = resolve(process.argv[2] || '_site');
const manifest = JSON.parse(await readFile(resolve(root, 'roms/manifest.json'), 'utf8'));
const rom = manifest.games.find(game => game.genre === 'action-rpg' && game.mapper === 'lorom');
assert.ok(rom, 'Missing LoROM action-RPG showcase');
const files = { '.html': 'text/html', '.js': 'text/javascript', '.wasm': 'application/wasm', '.json': 'application/json', '.svg': 'image/svg+xml', '.sfc': 'application/octet-stream', '.png': 'image/png' };
const server = createServer(async (req, res) => {
  try {
    const pathname = new URL(req.url, 'http://localhost').pathname;
    const relative = decodeURIComponent(pathname).replace(/^\/+/, '') || 'index.html';
    const filename = resolve(root, relative);
    if (!filename.startsWith(root + sep)) throw new Error('outside site');
    const content = await readFile(filename);
    res.writeHead(200, { 'Content-Type': files[extname(filename)] || 'application/octet-stream' });
    res.end(content);
  } catch {
    res.writeHead(404);
    res.end();
  }
});
await new Promise(resolve => server.listen(0, '127.0.0.1', resolve));
const origin = `http://127.0.0.1:${server.address().port}`;
let browser;
async function assertOneScreen(page, label) {
  const result = await page.evaluate(() => {
    const rect = selector => document.querySelector(selector).getBoundingClientRect();
    const within = r => r.left >= -1 && r.right <= innerWidth + 1 && r.top >= -1 && r.bottom <= innerHeight + 1;
    const contains = (a, b) => a.left <= b.left + 1 && a.top <= b.top + 1 && a.right >= b.right - 1 && a.bottom >= b.bottom - 1;
    const screen = rect('.screen-wrap');
    const stage = rect('.stage');
    const controls = [...document.querySelectorAll('.controller:not([hidden])')].filter(pad => pad.getClientRects().length);
    const overlap = (a, b) => a.left < b.right - 1 && a.right > b.left + 1 && a.top < b.bottom - 1 && a.bottom > b.top + 1;
    const bad = [];
    if (document.documentElement.scrollWidth > innerWidth + 1) bad.push('page width');
    if (document.documentElement.scrollHeight > innerHeight + 1) bad.push('page height');
    for (const selector of ['.deck-top', '.stage', '.screen-wrap', '.action-bar']) if (!within(rect(selector))) bad.push(selector);
    if (!contains(stage, screen) || screen.width < 100 || screen.height < 86) bad.push('screen containment/size');
    for (const pad of controls) {
      const box = pad.getBoundingClientRect();
      if (!within(box) || overlap(screen, box)) bad.push('controller bounds');
      for (const btn of pad.querySelectorAll('[data-btn]')) if (!contains(box, btn.getBoundingClientRect())) bad.push('button ' + btn.dataset.btn);
    }
    return { bad, viewport: [innerWidth, innerHeight], screen: [Math.round(screen.width), Math.round(screen.height)], pads: controls.length };
  });
  assert.deepEqual(result.bad, [], label + ': ' + JSON.stringify(result));
  return result;
}
try {
  browser = await chromium.launch({ headless: true, ...(process.env.CHROMIUM_PATH ? { executablePath: process.env.CHROMIUM_PATH } : {}) });
  const page = await browser.newPage({ viewport: { width: 320, height: 720 }, isMobile: true, hasTouch: true });
  const errors = [];
  page.on('pageerror', error => errors.push(error.message));
  await page.addInitScript(() => {
    window.testPads = [];
    window.testButtonCalls = [];
    window.testStepCalls = 0;
    Object.defineProperty(navigator, 'getGamepads', { value: () => window.testPads });
  });
  await page.route('**/snes-emulator.js', async route => {
    const response = await route.fetch();
    const original = await response.text();
    await route.fulfill({ response, body: original + `
const realStepFrame = SnesEmulator.prototype.step_frame;
SnesEmulator.prototype.step_frame = function() { window.testStepCalls++; return realStepFrame.call(this); };
const realSetButton = SnesEmulator.prototype.set_button;
SnesEmulator.prototype.set_button = function(player, button, pressed) {
  window.testButtonCalls.push([player, button, pressed]);
  return realSetButton.call(this, player, button, pressed);
};` });
  });
  const status = page.locator('#status');
  await page.route('**/roms/' + rom.file, route => route.fulfill({ body: Buffer.from('stale edge cache') }));
  await page.goto(origin + '/?rom=roms/' + encodeURIComponent(rom.file));
  await page.waitForFunction(() => document.querySelector('#status').textContent.startsWith('Ready:'), undefined, { timeout: 30000 });
  await assertOneScreen(page, '320×720 solo');
  assert.equal(await page.locator('.cart-btn').count(), manifest.games.length);
  assert.ok(!(await page.locator('#showcase-panel').isVisible()), 'Mobile library should be in a drawer');
  await page.locator('#library-open').tap();
  assert.equal(await page.locator('.cart-btn:visible').count(), manifest.games.filter(g => g.mapper === 'lorom').length);
  await page.locator('#mapper-filter').selectOption('hirom');
  assert.equal(await page.locator('.cart-btn:visible').count(), manifest.games.filter(g => g.mapper === 'hirom').length);
  await page.locator('#library-search').fill('not a cartridge');
  assert.equal(await page.locator('.cart-btn:visible').count(), 0);
  assert.ok(await page.locator('#library-empty').isVisible());
  await page.locator('#library-search').fill('crown');
  assert.equal(await page.locator('.cart-btn:visible').count(), 1);
  await page.locator('#library-search').fill('');
  await page.locator('#mapper-filter').selectOption('lorom');
  await page.locator('#library-close').tap();
  assert.ok(!(await page.locator('#showcase-panel').isVisible()));
  await page.locator('#play-btn').click();
  await page.waitForFunction(() => document.querySelector('#status').textContent.startsWith('Playing '), undefined, { timeout: 30000 });
  assert.match(await status.innerText(), /SHA-256 verified/);
  // Verify actual in-game input, not just an emulator boot or button CSS.
  // Aether Crown's stationary title uses bright lettering in BG3 row 7,
  // while its gameplay HUD uses row 0. Read the rendered canvas pixels.
  const brightPixels = ({ y, height, threshold, comparison }) => {
    const canvas = document.querySelector('#snes_canvas');
    const pixels = canvas.getContext('2d').getImageData(16, y, 224, height).data;
    let count = 0;
    for (let i = 0; i < pixels.length; i += 4) {
      if (pixels[i] >= 180 && pixels[i + 1] >= 170) count++;
    }
    return comparison === 'above' ? count > threshold : count < threshold;
  };
  await page.waitForFunction(brightPixels, { y: 56, height: 8, threshold: 40, comparison: 'above' });
  await page.keyboard.press('Enter');
  await page.waitForFunction(brightPixels, { y: 56, height: 8, threshold: 40, comparison: 'below' });
  // The SNES runtime intentionally debounces a new dialogue for 12 frames.
  await page.waitForTimeout(500);
  await page.locator('[data-player="0"] [data-btn="a"]').tap();
  await page.waitForFunction(brightPixels, { y: 0, height: 8, threshold: 40, comparison: 'above' });
  await page.locator('#options-open').click();
  const pausedAt = await page.evaluate(() => window.testStepCalls);
  await page.waitForTimeout(180);
  assert.equal(await page.evaluate(() => window.testStepCalls), pausedAt, 'Options must freeze native emulation');
  const downloadPromise = page.waitForEvent('download');
  await page.locator('#capture-frame').click();
  const screenshot = await downloadPromise;
  assert.equal(screenshot.suggestedFilename(), rom.file.replace(/\.sfc$/, '-frame.png'));
  const png = await readFile(await screenshot.path());
  assert.deepEqual(png.subarray(0, 8), Buffer.from([137,80,78,71,13,10,26,10]));
  await page.locator('#options-close').tap();
  await page.waitForFunction(n => window.testStepCalls > n, pausedAt);
  await page.evaluate(() => {
    const pad = index => ({ index, connected: true, buttons: Array.from({length: 16}, (_, i) => ({pressed: i === 1})), axes: [0,0] });
    window.testButtonCalls = [];
    window.testPads = [pad(0), pad(1)];
  });
  await page.waitForFunction(() => [0, 1].every(port => window.testButtonCalls.some(([p, b, on]) => p === port && b === 8 && on)));
  assert.match(await page.locator('#gamepad-status').textContent(), /P1 connected · P2 connected/);
  await page.evaluate(() => { window.testButtonCalls = []; window.testPads = [null, window.testPads[1]]; });
  await page.waitForFunction(() => window.testButtonCalls.some(([p,b,on]) => p === 0 && b === 8 && !on));
  assert.match(await page.locator('#gamepad-status').textContent(), /^Gamepads: P2 connected$/);
  await page.evaluate(() => { window.testButtonCalls = []; window.testPads = []; });
  await page.waitForFunction(() => window.testButtonCalls.some(([p,b,on]) => p === 1 && b === 8 && !on));
  await page.locator('#pause').click();
  assert.equal(await page.locator('#pause').innerText(), 'Resume');
  await page.locator('#reset').click();
  assert.equal(await page.locator('#pause').innerText(), 'Pause');
  await page.waitForFunction(() => document.querySelector('#status').textContent.startsWith('Playing '), undefined, { timeout: 30000 });
  await page.locator('#options-open').tap();
  await page.locator('#volume').fill('42');
  assert.equal(await page.locator('#volume-value').innerText(), '42%');
  await page.locator('#mute').click();
  assert.equal(await page.locator('#mute').innerText(), 'Unmute');
  await page.locator('#scan-toggle').click();
  assert.ok(await page.locator('#scanlines').isVisible());
  await page.locator('#options-close').tap();
  // Selecting an invalid file must show a useful error without killing the active ROM.
  await page.locator('#file').setInputFiles({ name: 'empty.sfc', mimeType: 'application/octet-stream', buffer: Buffer.alloc(0) });
  assert.match(await status.innerText(), /empty/i);
  // The real Iron Meridian cartridge must accept player-two keyboard Start
  // as well as independent gamepad ports. The rendered HUD changes on boot.
  const iron = manifest.games.find(game => game.genre === 'run-and-gun' && game.mapper === 'lorom');
  assert.ok(iron, 'Missing LoROM run-and-gun showcase');
  await page.goto(origin + '/?rom=roms/' + encodeURIComponent(iron.file));
  await page.waitForFunction(() => document.querySelector('#status').textContent.startsWith('Ready:'), undefined, { timeout: 30000 });
  await page.locator('#play-btn').click();
  await page.waitForFunction(() => document.querySelector('#status').textContent.startsWith('Playing '), undefined, { timeout: 30000 });
  await page.waitForFunction(brightPixels, { y: 56, height: 8, threshold: 40, comparison: 'above' });
  // A second on-screen controller can start actual native co-op without a keyboard.
  await page.locator('#p2-toggle').tap();
  assert.ok(await page.locator('#controller-p2').isVisible());
  await assertOneScreen(page, '320×720 dual');
  await page.setViewportSize({ width: 360, height: 640 });
  await assertOneScreen(page, '360×640 dual');
  await page.setViewportSize({ width: 667, height: 375 });
  await assertOneScreen(page, '667×375 landscape dual');
  await page.setViewportSize({ width: 320, height: 720 });
  await page.locator('#controller-p2 [data-btn="start"]').tap();
  await page.waitForFunction(() => window.testButtonCalls.some(([p,b,on]) => p === 1 && b === 3 && on));
  await page.waitForFunction(brightPixels, { y: 16, height: 8, threshold: 30, comparison: 'above' });
  await page.locator('#reset').click();
  await page.waitForFunction(() => document.querySelector('#status').textContent.startsWith('Playing '), undefined, { timeout: 30000 });
  await page.waitForFunction(brightPixels, { y: 56, height: 8, threshold: 40, comparison: 'above' });
  await page.evaluate(() => { window.testButtonCalls = []; });
  await page.keyboard.press('NumpadEnter');
  await page.waitForFunction(brightPixels, { y: 16, height: 8, threshold: 30, comparison: 'above' });
  await page.keyboard.down('KeyX');
  await page.keyboard.down('Numpad3');
  await page.waitForFunction(() => [0, 1].every(port => window.testButtonCalls.some(([p,b,on]) => p === port && b === 8 && on)));
  await page.keyboard.up('KeyX');
  await page.keyboard.up('Numpad3');
  await page.goto(origin + '/?rom=%25xy');
  await page.waitForFunction(() => document.querySelector('#status').textContent.includes('Invalid ROM URL'));
  // A hosted deep link must enforce the exact manifest hash, just like the shelf.
  await page.route('**/roms/' + rom.browser_file, route => route.fulfill({ body: Buffer.from('tampered') }));
  await page.goto(origin + '/?rom=' + encodeURIComponent('roms/' + rom.file + '?cache=old'));
  await page.waitForFunction(() => document.querySelector('#status').textContent.includes('SHA-256 mismatch'));
  assert.ok(!(await page.locator('#play-btn').isVisible()));
  const desktop = await browser.newPage({ viewport: { width: 1440, height: 900 } });
  desktop.on('pageerror', error => errors.push(error.message));
  await desktop.goto(origin);
  await desktop.waitForFunction(() => document.querySelector('#status').textContent.startsWith('Ready:'));
  assert.match(await desktop.locator('#now-title').innerText(), /IRON MERIDIAN/);
  assert.ok(await desktop.locator('#controllers').isVisible(), 'Desktop should show the retro controller by default');
  await assertOneScreen(desktop, '1440×900 solo');
  const screen = await desktop.locator('.screen-wrap').boundingBox();
  const library = await desktop.locator('#showcase-panel').boundingBox();
  assert.ok(screen.width >= 550 && library.x > screen.x + screen.width, 'Desktop player must have a large screen beside the library');
  await desktop.locator('#play-btn').click();
  await desktop.waitForFunction(() => document.querySelector('#status').textContent.startsWith('Playing '));
  await desktop.locator('#full').click();
  await desktop.waitForFunction(() => document.querySelector('#full').textContent === 'Exit fullscreen');
  await desktop.locator('#full').click();
  await desktop.waitForFunction(() => document.querySelector('#full').textContent === 'Fullscreen');
  await desktop.locator('#touch-toggle').click();
  assert.ok(!(await desktop.locator('#controllers').isVisible()));
  const expanded = await assertOneScreen(desktop, '1440×900 gamepad');
  assert.ok(expanded.screen[1] > screen.height, 'Hiding the touch controls must enlarge the screen');
  await desktop.locator('#touch-toggle').click();
  assert.ok(await desktop.locator('#controllers').isVisible());
  await desktop.locator('#p2-toggle').click();
  assert.ok(await desktop.locator('#controller-p2').isVisible());
  await assertOneScreen(desktop, '1440×900 dual');
  await desktop.setViewportSize({ width: 1280, height: 720 });
  await assertOneScreen(desktop, '1280×720 dual');
  await desktop.setViewportSize({ width: 1024, height: 600 });
  await assertOneScreen(desktop, '1024×600 dual');
  await desktop.setViewportSize({ width: 800, height: 600 });
  await assertOneScreen(desktop, '800×600 compact dual');
  await desktop.locator('#library-open').click();
  assert.ok(await desktop.locator('#showcase-panel').isVisible());
  await desktop.locator('#library-close').click();
  await desktop.close();
  assert.deepEqual(errors, []);
  console.log('PASS Chromium: viewport-fitted retro console, modal pause/resume, cartridge search/format, real ROM boot, P1/P2 touch and keyboard, native co-op HUD, PNG screenshot, independent gamepads, deep-link verification, pause/reset, volume, mute, scanlines, fullscreen, invalid file and URL');
} finally {
  await browser?.close();
  server.close();
}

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
const files = { '.html': 'text/html', '.js': 'text/javascript', '.wasm': 'application/wasm', '.json': 'application/json', '.svg': 'image/svg+xml', '.sfc': 'application/octet-stream' };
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
try {
  browser = await chromium.launch({ headless: true });
  const page = await browser.newPage({ viewport: { width: 320, height: 720 }, isMobile: true, hasTouch: true });
  const errors = [];
  page.on('pageerror', error => errors.push(error.message));
  const status = page.locator('#status');
  await page.route('**/roms/' + rom.file, route => route.fulfill({ body: Buffer.from('stale edge cache') }));
  await page.goto(origin + '/?rom=roms/' + encodeURIComponent(rom.file));
  await page.waitForFunction(() => document.querySelector('#status').textContent.startsWith('Ready:'), undefined, { timeout: 30000 });
  assert.equal(await page.locator('.cart-btn').count(), manifest.games.length);
  assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), 'Mobile layout overflows');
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
  await page.locator('[data-btn="a"]').tap();
  await page.waitForFunction(brightPixels, { y: 0, height: 8, threshold: 40, comparison: 'above' });
  await page.locator('#pause').click();
  assert.equal(await page.locator('#pause').innerText(), 'Resume');
  await page.locator('#reset').click();
  assert.equal(await page.locator('#pause').innerText(), 'Pause');
  await page.waitForFunction(() => document.querySelector('#status').textContent.startsWith('Playing '), undefined, { timeout: 30000 });
  await page.locator('#mute').click();
  assert.equal(await page.locator('#mute').innerText(), 'Unmute');
  await page.locator('#scan-toggle').click();
  assert.ok(await page.locator('#scanlines').isVisible());
  // Selecting an invalid file must show a useful error without killing the active ROM.
  await page.locator('#file').setInputFiles({ name: 'empty.sfc', mimeType: 'application/octet-stream', buffer: Buffer.alloc(0) });
  assert.match(await status.innerText(), /empty/i);
  await page.goto(origin + '/?rom=%25xy');
  await page.waitForFunction(() => document.querySelector('#status').textContent.includes('Invalid ROM URL'));
  // A hosted deep link must enforce the exact manifest hash, just like the shelf.
  await page.route('**/roms/' + rom.browser_file, route => route.fulfill({ body: Buffer.from('tampered') }));
  await page.goto(origin + '/?rom=' + encodeURIComponent('roms/' + rom.file + '?cache=old'));
  await page.waitForFunction(() => document.querySelector('#status').textContent.includes('SHA-256 mismatch'));
  assert.ok(!(await page.locator('#play-btn').isVisible()));
  assert.deepEqual(errors, []);
  console.log('PASS Chromium: mobile layout, real ROM boot, keyboard Start, touch dialogue, deep-link verification, pause/reset, mute, scanlines, invalid file and URL');
} finally {
  await browser?.close();
  server.close();
}

// Test the exact checked-in WASM/JS pair that Pages serves, not a mocked emulator.
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFile } from 'node:fs/promises';
import { resolve } from 'node:path';

const site = resolve(process.argv[2] || '_site');
const glue = await readFile(resolve(site, 'snes-emulator.js'), 'utf8');
// A data URL avoids requiring package.json type=module for the generated .js file.
// Pass bytes directly so initialization does not try to fetch a file:// URL.
const { default: init, SnesEmulator } = await import('data:text/javascript;base64,' + Buffer.from(glue).toString('base64'));
const wasm = await init({ module_or_path: await readFile(resolve(site, 'snes-emulator_bg.wasm')) });
const manifest = JSON.parse(await readFile(resolve(site, 'roms/manifest.json'), 'utf8'));
assert.equal(manifest.verification, 'build_only');
for (const genre of ['platformer', 'action-rpg', 'shmup', 'mode7-racer']) {
  for (const mapper of ['lorom', 'hirom']) {
    assert.ok(manifest.games.some(game => game.genre === genre && game.mapper === mapper), `Missing ${genre}/${mapper} cartridge`);
  }
}
const seen = new Set();
for (const game of manifest.games) {
  assert.match(game.file, /^[\w.-]+\.sfc$/);
  assert.ok(!seen.has(game.file), 'Duplicate cartridge');
  seen.add(game.file);
  const bytes = await readFile(resolve(site, 'roms', game.file));
  assert.equal(bytes.length, game.bytes);
  assert.equal(createHash('sha256').update(bytes).digest('hex'), game.sha256);
  assert.equal(game.browser_file, `by-sha256/${game.sha256}/${game.file}`);
  assert.deepEqual(await readFile(resolve(site, 'roms', game.browser_file)), bytes);
  const emu = new SnesEmulator(44100);
  try {
    const metadata = emu.load_rom(bytes);
    assert.match(metadata, game.mapper === 'hirom' ? /HiROM/ : /LoROM/);
    let peak = 0;
    let audioSamples = 0;
    let bestColors = 0;
    const roadFrames = new Set();
    for (let f = 0; f < 180; f++) {
      emu.set_button(0, 3, (f >= 22 && f <= (game.genre === "mode7-racer" ? 50 : 26)));
      emu.set_button(0, 8, (f >= 42 && f <= 46) || (game.genre === 'shmup' && f >= 60) || (game.genre === 'mode7-racer' && f >= 54));
      emu.set_button(0, 7, (f >= 60 && f <= 110));
      emu.step_frame();
      const audio = emu.drain_audio();
      assert.equal(audio.length % 2, 0);
      for (const sample of audio) {
        assert.ok(Number.isFinite(sample), 'Non-finite audio sample');
        peak = Math.max(peak, Math.abs(sample));
      }
      audioSamples += audio.length;
      if (f % 30 === 29) {
        const frame = new Uint8Array(wasm.memory.buffer, emu.frame_ptr(), emu.frame_len());
        assert.equal(frame.length, emu.frame_width() * emu.frame_height() * 4);
        const colors = new Set();
        for (let i = 0; i < frame.length; i += 4) {
          colors.add((frame[i] << 16) | (frame[i + 1] << 8) | frame[i + 2]);
        }
        bestColors = Math.max(bestColors, colors.size);
        if (game.genre === 'mode7-racer' && f >= 59) {
          // Exclude HUD and the car; prove the native road actually moves.
          roadFrames.add(createHash('sha256').update(frame.subarray(80 * 256 * 4, 170 * 256 * 4)).digest('hex'));
        }
      }
    }
    assert.equal(emu.frame_width(), 256);
    assert.equal(emu.frame_height(), 224);
    assert.ok(bestColors >= 8, `${game.file}: blank or corrupt video (colors=${bestColors})`);
    if (game.genre === "mode7-racer") assert.ok(roadFrames.size >= 2, `${game.file}: static Mode 7 road`);
    assert.ok(audioSamples > 0 && peak > 0.001, `${game.file}: silent audio`);
    emu.clear_buttons();
    emu.reset();
    emu.step_frame();
    console.log(`PASS ${game.file}: ${metadata}, ${bestColors} colors, peak audio ${peak.toFixed(4)}`);
  } finally {
    emu.free();
  }
}

// Test the exact checked-in WASM/JS pair that Pages serves, not a mocked emulator.
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFile, writeFile, mkdir } from 'node:fs/promises';
import { deflateSync } from 'node:zlib';
import { resolve } from 'node:path';

const site = resolve(process.argv[2] || '_site');
const glue = await readFile(resolve(site, 'snes-emulator.js'), 'utf8');
// A data URL avoids requiring package.json type=module for the generated .js file.
// Pass bytes directly so initialization does not try to fetch a file:// URL.
const { default: init, SnesEmulator } = await import('data:text/javascript;base64,' + Buffer.from(glue).toString('base64'));
const wasm = await init({ module_or_path: await readFile(resolve(site, 'snes-emulator_bg.wasm')) });
const manifest = JSON.parse(await readFile(resolve(site, 'roms/manifest.json'), 'utf8'));
assert.equal(manifest.verification, 'build_only');
for (const genre of ['platformer', 'action-rpg', 'shmup', 'mode7-racer', 'run-and-gun', 'jrpg', 'tactics', 'fighting', 'beat-em-up', 'sports']) {
  for (const mapper of ['lorom', 'hirom']) {
    assert.ok(manifest.games.some(game => game.genre === genre && game.mapper === mapper), `Missing ${genre}/${mapper} cartridge`);
  }
}
// A dependency-free PNG encoder for the exact native WASM framebuffer.
// No artist mockup or separately rendered image can get into the gallery.
function pngFrame(rgba, width, height) {
  const chunk = (name, data) => {
    const type = Buffer.from(name);
    const body = Buffer.concat([type, data]);
    let crc = 0xffffffff;
    for (const byte of body) {
      crc ^= byte;
      for (let bit = 0; bit < 8; bit++) crc = (crc >>> 1) ^ ((crc & 1) ? 0xedb88320 : 0);
    }
    const length = Buffer.alloc(4), checksum = Buffer.alloc(4);
    length.writeUInt32BE(data.length);
    checksum.writeUInt32BE((crc ^ 0xffffffff) >>> 0);
    return Buffer.concat([length, body, checksum]);
  };
  const header = Buffer.alloc(13);
  header.writeUInt32BE(width);
  header.writeUInt32BE(height, 4);
  header[8] = 8;
  header[9] = 6; // RGBA
  const scanlines = Buffer.alloc(height * (1 + width * 4));
  for (let y = 0; y < height; y++) {
    scanlines.set(rgba.subarray(y * width * 4, (y + 1) * width * 4), y * (1 + width * 4) + 1);
  }
  return Buffer.concat([Buffer.from([137,80,78,71,13,10,26,10]), chunk('IHDR', header), chunk('IDAT', deflateSync(scanlines)), chunk('IEND', Buffer.alloc(0))]);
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
    const relayFrames = new Set();
    const expansionFrames = new Set();
    const expanded = ['jrpg', 'tactics', 'fighting', 'beat-em-up', 'sports'].includes(game.genre);
    let relayP2Hud = 0;
    for (let f = 0; f < 180; f++) {
      const relay = game.genre === 'run-and-gun';
      emu.set_button(relay ? 1 : 0, 3, (f >= 22 && f <= (game.genre === "mode7-racer" ? 50 : 26)));
      if (relay) {
        emu.set_button(0, 4, f >= 35 && f <= 155);
        emu.set_button(1, 4, f >= 45 && f <= 155);
        emu.set_button(1, 6, f >= 34 && f <= 45);
        emu.set_button(1, 8, f >= 42 && f <= 165);
        emu.set_button(1, 1, f >= 60 && f <= 64);
      }
      emu.set_button(0, 8, (f >= 42 && f <= 46) || (game.genre === 'shmup' && f >= 60) || (game.genre === 'mode7-racer' && f >= 54) || (relay && f >= 40));
      emu.set_button(0, 7, !relay && (f >= 60 && f <= 110));
      if (expanded) {
        const sports = game.genre === 'sports';
        const tactics = game.genre === 'tactics';
        emu.set_button(0, 7, sports ? f >= 45 && f <= 59 : tactics ? f >= 48 && f % 24 === 0 : f >= 45 && f <= 160);
        emu.set_button(0, 4, sports && f >= 45 && f <= 59);
        emu.set_button(0, 8, sports ? f >= 70 && f % 32 === 0 : tactics ? f >= 48 && f % 24 === 6 : f >= 48 && f % 8 === 0);
        emu.set_button(0, 9, ['fighting', 'beat-em-up'].includes(game.genre) && f >= 48 && f % 24 === 0);
        emu.set_button(0, 0, tactics && f >= 48 && f % 24 === 12);
      }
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
        if (relay && f >= 59) {
          // The P2-only native gold HUD occupies row 2; prove co-op actually
          // started rather than just seeing the second set_button calls.
          let gold = 0;
          for (let y = 16; y < 24; y++) {
            for (let x = 8; x < 120; x++) {
              const i = (y * 256 + x) * 4;
              if (frame[i] > 220 && frame[i + 1] > 195 && frame[i + 2] < 190) gold++;
            }
          }
          relayP2Hud = Math.max(relayP2Hud, gold);
          relayFrames.add(createHash('sha256').update(frame.subarray(40 * 256 * 4, 210 * 256 * 4)).digest('hex'));
          if (game.mapper === 'lorom' && f === 119) {
            await mkdir(resolve(site, 'showcase'), { recursive: true });
            await writeFile(resolve(site, 'showcase/iron_meridian.png'), pngFrame(frame, emu.frame_width(), emu.frame_height()));
          }
        }
        if (expanded && f >= 59) {
          expansionFrames.add(createHash('sha256').update(frame.subarray(8 * 256 * 4, 210 * 256 * 4)).digest('hex'));
          if (game.mapper === 'lorom' && f === 119) {
            await mkdir(resolve(site, 'showcase'), { recursive: true });
            await writeFile(resolve(site, 'showcase', game.file.replace(/\.sfc$/, '.png')), pngFrame(frame, emu.frame_width(), emu.frame_height()));
          }
        }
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
    if (game.genre === "run-and-gun") {
      assert.ok(relayFrames.size >= 2, `${game.file}: static relay gameplay`);
      assert.ok(relayP2Hud > 25, `${game.file}: missing native P2 HUD (gold pixels=${relayP2Hud})`);
    }
    if (expanded) assert.ok(expansionFrames.size >= 2, `${game.file}: static expansion gameplay`);
    assert.ok(audioSamples > 0 && peak > 0.001, `${game.file}: silent audio`);
    if (game.genre === 'run-and-gun') {
      // Exercise the cartridge's native Start pause, not the browser's
      // frame-loop pause: continue clocking the WASM console throughout.
      const step = n => {
        for (let i = 0; i < n; i++) { emu.step_frame(); emu.drain_audio(); }
      };
      const hash = () => createHash('sha256').update(
        new Uint8Array(wasm.memory.buffer, emu.frame_ptr(), emu.frame_len())
      ).digest('hex');
      emu.clear_buttons();
      step(3);
      emu.set_button(1, 3, true);
      step(5);
      emu.clear_buttons();
      step(3);
      const pausedFrame = hash();
      for (const player of [0,1]) {
        emu.set_button(player, 4, true);
        emu.set_button(player, 8, true);
      }
      step(12);
      assert.equal(hash(), pausedFrame, `${game.file}: native pause did not freeze the framebuffer`);
      emu.clear_buttons();
      emu.set_button(0, 3, true);
      step(5);
      emu.clear_buttons();
      step(4);
      assert.notEqual(hash(), pausedFrame, `${game.file}: native P1 Start did not resume the co-op pause`);
    }
    emu.clear_buttons();
    emu.reset();
    emu.step_frame();
    console.log(`PASS ${game.file}: ${metadata}, ${bestColors} colors, peak audio ${peak.toFixed(4)}`);
  } finally {
    emu.free();
  }
}

// Kullanım: node kare.js <html> <çıktı-klasörü> t1 t2 ...   (belirli anların PNG'leri)
//           node kare.js <html> --video <çıktı.mp4> [fps]       (tüm animasyonu ffmpeg'e akıtır)
const puppeteer = require('puppeteer-core');
const { spawn } = require('child_process');
const path = require('path');
(async () => {
  const [html, out, ...rest] = process.argv.slice(2);
  const browser = await puppeteer.launch({ executablePath: '/usr/bin/google-chrome-stable', headless: true,
    args: ['--no-sandbox', '--disable-gpu-vsync', '--force-device-scale-factor=1', '--allow-file-access-from-files'] });
  const page = await browser.newPage();
  await page.setViewport({ width: 1920, height: 1080, deviceScaleFactor: 1 });
  page.on('console', m => console.log('[sayfa]', m.text()));
  page.on('pageerror', e => { console.error('[HATA]', e.message); process.exitCode = 2; });
  await page.goto('file://' + path.resolve(html) + '?capture=1', { waitUntil: 'load' });
  const grab = async t => {
    const b64 = await page.evaluate(t => { renderAt(t); return document.getElementById('c').toDataURL('image/png').split(',')[1]; }, t);
    return Buffer.from(b64, 'base64');
  };
  if (out === '--video') {
    const file = rest[0], fps = +(rest[1] || 30), dur = await page.evaluate(() => DUR);
    const ff = spawn('ffmpeg', ['-y', '-loglevel', 'error', '-f', 'image2pipe', '-framerate', String(fps), '-i', '-',
      '-c:v', 'libx264', '-preset', 'slow', '-crf', '17', '-pix_fmt', 'yuv420p', '-movflags', '+faststart', file], { stdio: ['pipe', 'inherit', 'inherit'] });
    const n = Math.round(dur * fps) + 1; const t0 = Date.now();
    for (let i = 0; i < n; i++) { const buf = await grab(i / fps); if (!ff.stdin.write(buf)) await new Promise(r => ff.stdin.once('drain', r)); if (i % 60 === 0) console.log(`kare ${i}/${n}`); }
    ff.stdin.end(); await new Promise(r => ff.on('close', r)); console.log('bitti', ((Date.now() - t0) / 1000).toFixed(1) + 's');
  } else {
    const fs = require('fs'); fs.mkdirSync(out, { recursive: true });
    for (const s of rest) { const t0 = Date.now(); fs.writeFileSync(path.join(out, `t${s}.png`), await grab(+s)); console.log(s, Date.now() - t0, 'ms'); }
  }
  await browser.close();
})();

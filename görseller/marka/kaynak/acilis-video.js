// Kullanım: node acilis-video.js <yurt-acilis.svg> <klasör> t1 t2 ...        (anlık PNG'ler)
//           node acilis-video.js <yurt-acilis.svg> --video <çıktı.mp4> <süre> [fps] [başlangıç]
// Açılış:          --video yurt-acilis.mp4 3.8 30
// Bekleme döngüsü: --video yurt-bekleme.mp4 3.2 30 3.8   (son kare atılır, video kesintisiz döner)
//           node acilis-video.js <yurt-acilis.svg> --cikis <çıktı.mp4> [fps]
// Çıkış: durgun logo, D panel simgesine uçar (önde ve sonda yarım saniye bekleme)
const path = require('path'), fs = require('fs');
// puppeteer-core marka klasörünün dışına kurulur: ~/yurt-araclar (ya da YURT_ARACLAR ortam değişkeni)
const os = require('os');
const puppeteer = require(require.resolve('puppeteer-core', { paths: [process.env.YURT_ARACLAR || path.join(os.homedir(), 'yurt-araclar'), process.cwd(), __dirname] }));
const { spawn } = require('child_process');
(async () => {
  const [svg, out, ...rest] = process.argv.slice(2);
  const browser = await puppeteer.launch({ executablePath: '/usr/bin/google-chrome-stable', headless: true, args: ['--no-sandbox', '--force-device-scale-factor=1'] });
  const page = await browser.newPage();
  await page.setViewport({ width: 1920, height: 1080, deviceScaleFactor: 1 });
  page.on('pageerror', e => { console.error('[HATA]', e.message); process.exitCode = 2; });
  await page.goto('file://' + path.resolve(svg), { waitUntil: 'load' });
  await page.evaluate(() => document.getAnimations().forEach(a => a.pause()));
  const grab = async t => { await page.evaluate(t => document.getAnimations().forEach(a => { a.currentTime = t * 1000; }), t);
    await page.evaluate(() => new Promise(r => requestAnimationFrame(() => requestAnimationFrame(r))));
    return page.screenshot({ type: 'png', clip: { x: 0, y: 0, width: 1920, height: 1080 } }); };
  if (out === '--cikis') {
    const [file, fpsS] = rest, fps = +(fpsS || 30);
    const [acilis, cikis] = await page.evaluate(() => [+document.documentElement.dataset.acilis, +document.documentElement.dataset.cikis]);
    const pre = .5, dur = pre + cikis + .6, n = Math.round(dur * fps) + 1;
    await page.evaluate(t => document.getAnimations().forEach(a => { a.currentTime = t * 1000; }), acilis);
    const ff = spawn('ffmpeg', ['-y', '-loglevel', 'error', '-f', 'image2pipe', '-framerate', String(fps), '-i', '-',
      '-c:v', 'libx264', '-preset', 'slow', '-crf', '16', '-tune', 'animation', '-pix_fmt', 'yuv420p', '-movflags', '+faststart', file], { stdio: ['pipe', 'inherit', 'inherit'] });
    let started = false;
    for (let i = 0; i < n; i++) {
      const t = i / fps;
      if (t >= pre && !started) { started = true;
        await page.evaluate(() => { const old = new Set(document.getAnimations()); document.documentElement.classList.add('cikis');
          getComputedStyle(document.documentElement).opacity;
          window.__cikis = document.getAnimations().filter(a => !old.has(a)); window.__cikis.forEach(a => a.pause()); }); }
      if (started) await page.evaluate(ms => window.__cikis.forEach(a => { a.currentTime = ms; }), (t - pre) * 1000);
      await page.evaluate(() => new Promise(r => requestAnimationFrame(() => requestAnimationFrame(r))));
      const b = await page.screenshot({ type: 'png', clip: { x: 0, y: 0, width: 1920, height: 1080 } });
      if (!ff.stdin.write(b)) await new Promise(r => ff.stdin.once('drain', r));
    }
    ff.stdin.end(); await new Promise(r => ff.on('close', r)); console.log('bitti', n, 'kare');
  } else if (out === '--video') {
    const [file, dur, fpsS, startS] = rest, fps = +(fpsS || 30), start = +(startS || 0), n = Math.round(+dur * fps) + (start ? 0 : 1);
    const ff = spawn('ffmpeg', ['-y', '-loglevel', 'error', '-f', 'image2pipe', '-framerate', String(fps), '-i', '-',
      '-c:v', 'libx264', '-preset', 'slow', '-crf', '16', '-tune', 'animation', '-pix_fmt', 'yuv420p', '-movflags', '+faststart', file], { stdio: ['pipe', 'inherit', 'inherit'] });
    for (let i = 0; i < n; i++) { const b = await grab(start + i / fps); if (!ff.stdin.write(b)) await new Promise(r => ff.stdin.once('drain', r)); }
    ff.stdin.end(); await new Promise(r => ff.on('close', r)); console.log('bitti', n, 'kare');
  } else {
    fs.mkdirSync(out, { recursive: true });
    for (const s of rest) fs.writeFileSync(path.join(out, `t${s}.png`), await grab(+s));
  }
  await browser.close();
})();

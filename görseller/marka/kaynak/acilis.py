#!/usr/bin/env python3
"""Yurt açılış animasyonu, üç bölüm:

  1. Açılış (bir kez): siyah zeminde, ekranın ortasında yay çizilir, ip gerilir, ok bırakılır; ok
     yazının üstünden geçerken "Yurt" belirir, ardından Göktürk yazısı sağdan sola gelir.
  2. Bekleme (sistem hazır olana kadar, kesintisiz döngü): ip yeniden yavaşça gerilir ve bırakılır;
     okun yolundan bir turkuaz ışık geçer, "Yurt" harfleri ışığı yakalar, sonra Göktürk harfleri
     sağdan sola parıldar. Döngünün başı ve sonu logonun durgun hâlidir.
  3. Çıkış (hazır olunca): yazılar söner, D küçülerek panel simgesinin yerine uçar ve yolda panel
     simgesinin (ikon/svg/yurt-ikon-panel.svg) kalın çizgilerine dönüşür. HTML'de yurtHazir()
     çağrısı süren bekleme turunu tamamlatıp çıkışı başlatır; hedef konum ona verilebilir.

Tek kaynak: CSS animasyonlu bir SVG ve onu saran tam ekran HTML. Videolar acilis-video.js ile
bu SVG'den kare kare dökülür.

    python3 acilis.py <çıktı-klasörü>      ->  yurt-acilis.svg, yurt-acilis.html
"""
import math, sys, os

W, H = 1920, 1080
BG, LIGHT, TURQ, RED = '#000000', '#F3EEE5', '#41B4CE', '#9E3B2E'

# ---------------- zaman çizelgesi (saniye) ----------------
INTRO = 3.8                    # açılış; sonunda logo durgun
LOOP = 3.2                     # bekleme döngüsünün bir turu
EXIT = 1.5                     # çıkış: yazı söner, D panel simgesine uçar
# D'nin gideceği yer: panel simgesinin kutusu (sol üst köşe ve kenar, ekran pikseli).
# Asıl konum belli olunca burası ya da yurtHazir({x, y, boyut}) ile değiştirilir.
TRAY = dict(x=1878, y=5, boyut=22)
T = dict(bow0=.30, bow1=.95, str0=.85, arrow0=1.05, draw0=1.20, draw1=1.75, release=1.95)
# bekleme döngüsü içindeki anlar (döngü başından itibaren)
L = dict(pull1=.9, release=1.0, pulse1=1.75, glint0=1.6, rest=2.7)

# ---------------- yerleşim (marka kilidiyle aynı oranlar) ----------------
M, TS, GAP = 3.0, 4.1, 26
BOW_W, TEXT_W = 100 * M, 143.9 * TS
X0 = W / 2 - (BOW_W + GAP + TEXT_W) / 2
CY = 522
LX = X0 + BOW_W + GAP
TEXT_END = LX + TEXT_W
BX, BY, BS = X0 + M * 22.6, CY - 50 * M - 6 + M * 89.34, M * .109589      # yay yolu -> ekran
P = lambda px, py: (BX + BS * px, BY - BS * py)
GS = .86 * TS / 2.6
GX, GY = W / 2 - 148 * GS / 2, CY + 84 * TS / 2.6

BOW_ARC = 'M172 700 Q802 359 172 18'
LATIN = [(4.00, 'M18 663 35 690H158L308 397L458 690H581L598 663L380 244V0H236V244Z'), (45.07, 'M68 162V528H206V152Q206 120 238 120H384V528H522V0H230Q68 0 68 162Z'), (84.67, 'M68 0V460Q105 528 210 528H318L378 483V408H247Q217 408 206 393V0Z'), (111.60, 'M68 162V690H206V528H378V408H206V152Q206 120 238 120H388V45L328 0H230Q68 0 68 162Z')]
# Göktürk: soldan sağa t, r, u, y; sağdan sola belirir (y önce)
GOKTURK = [(0.97, 'M279 0 71 228 279 434V608L89 453L45 517L324 742L603 517L559 453L369 608V434L577 228L369 0ZM324 76 464 226 324 368 184 226Z'), (45.56, 'M416 0V417L141 259L87 304Q106 349 116.0 397.0Q126 445 126 499Q126 609 60 714H155Q181 666 197.0 615.5Q213 565 213 504Q213 478 210.0 444.5Q207 411 196 381L416 509V714H506V0Z'), (80.92, 'M100 0V65Q100 107 105.0 142.0Q110 177 126.0 210.0Q142 243 173.0 278.5Q204 314 256 357Q204 400 173.0 435.5Q142 471 126.0 504.0Q110 537 105.0 572.0Q100 607 100 649V714H190V667Q190 622 195.0 588.5Q200 555 219.0 523.0Q238 491 278.0 452.0Q318 413 387 357Q318 301 278.0 262.0Q238 223 219.0 191.0Q200 159 195.0 125.5Q190 92 190 47V0Z'), (108.26, 'M165 -6 100 23V692L163 724Q275 680 357.5 625.5Q440 571 485.5 505.5Q531 440 531 361Q531 294 488.0 227.5Q445 161 363.0 101.0Q281 41 165 -6ZM190 95Q234 115 278.5 142.5Q323 170 360.0 204.0Q397 238 419.0 277.0Q441 316 441 359Q441 429 379.5 496.5Q318 564 190 622Z')]

# ---------------- hareket ----------------
clamp = lambda x, a=0., b=1.: min(b, max(a, x))
seg = lambda t, a, b: clamp((t - a) / (b - a))
ease = lambda x: x * x * (3 - 2 * x)
ease_out = lambda x: 1 - (1 - x) ** 3
lerp = lambda a, b, k: a + (b - a) * k
bump = lambda t, a, b: math.sin(math.pi * seg(t, a, b)) ** 2      # a..b arasında 0 -> 1 -> 0

ARROW_LEN = 200
NOCK_REST, NOCK_DRAWN, NOCK_LOOP = 172, -30, -58   # ipin dinlenme, logodaki ve beklemede gerilmiş hâli
V0, ACC = 1300., 900.                     # okun hızı ve ivmesi (piksel/sn)
TIP0 = P(NOCK_DRAWN, 359)[0] + ARROW_LEN
NOCK_Y = P(0, 359)[1]

def nock(t):                               # açılış
    if t < T['draw0']: return NOCK_REST
    if t < T['release']: return lerp(NOCK_REST, NOCK_DRAWN, ease_out(seg(t, T['draw0'], T['draw1'])))
    d = t - T['release']
    snap = NOCK_REST + (NOCK_DRAWN - NOCK_REST) * math.exp(-d * 13) * math.cos(d * 46)   # bırakınca titreşir
    return lerp(snap, NOCK_DRAWN, ease(seg(t, T['release'] + .7, T['release'] + 1.5)))   # sonra logodaki gergin hâline döner

def nock_loop(u):                          # bekleme: hafifçe gerilip bırakılır, logodaki hâline döner
    if u < L['release']: return lerp(NOCK_DRAWN, NOCK_LOOP, ease(seg(u, 0, L['pull1'])))
    d = u - L['release']
    return NOCK_DRAWN + (NOCK_LOOP - NOCK_DRAWN) * math.exp(-d * 12) * math.cos(d * 46) * (1 - seg(u, L['rest'] - .5, L['rest']))

def tip(t):
    if t < T['release']: return P(nock(t), 359)[0] + ARROW_LEN
    d = t - T['release']; return TIP0 + V0 * d + ACC * d * d

def time_at(x):
    c = TIP0 - x; return T['release'] + (-V0 + math.sqrt(V0 * V0 - 4 * ACC * c)) / (2 * ACC)

T['text0'], T['text1'] = time_at(LX), time_at(TEXT_END)
PULSE_X0, PULSE_X1 = P(NOCK_DRAWN, 359)[0], TEXT_END + 260
pulse_x = lambda u: lerp(PULSE_X0, PULSE_X1, ease_out(seg(u, L['release'], L['pulse1'])) ** 1.15)

# ---------------- CSS anahtar kareleri ----------------
css = []
def keyframes(name, samples, dur):
    """samples: [(t, 'özellikler')] -> @keyframes; ardışık aynı değerler kırpılır."""
    out, last = [], None
    for i, (t, v) in enumerate(samples):
        nxt = samples[i + 1][1] if i + 1 < len(samples) else None
        if v == last and v == nxt: continue
        out.append(f'{100 * t / dur:.3f}%{{{v}}}'); last = v
    css.append(f'@keyframes {name}{{{"".join(out)}}}')
def sample(f, t0, t1, fps=60):
    n = max(2, int((t1 - t0) * fps) + 1)
    return [(t0 + (t1 - t0) * i / (n - 1), f(t0 + (t1 - t0) * i / (n - 1))) for i in range(n)]
intro = lambda name, f, fps=60: keyframes(name, sample(f, 0, INTRO, fps), INTRO)
loop = lambda name, f, fps=60: keyframes(name, sample(f, 0, LOOP, fps), LOOP)

def string_tf(n, sign):
    dx = n - 172
    return f'transform:rotate({-sign * math.degrees(math.atan2(dx, 341)):.3f}deg) scaleY({math.hypot(dx, 341) / 341:.4f})'

# --- açılış
intro('yay', lambda t: f'stroke-dashoffset:{1 - ease(seg(t, T["bow0"], T["bow1"])):.4f}', 30)
intro('ipU', lambda t: string_tf(nock(t), 1))
intro('ipA', lambda t: string_tf(nock(t), -1))
intro('ipO', lambda t: f'opacity:{ease(seg(t, T["str0"], T["str0"] + .25)):.3f}', 20)
def arrow(t):
    x = tip(t); op = ease(seg(t, T['arrow0'], T['arrow0'] + .2)) * (1 if x < W + ARROW_LEN + 20 else 0)
    return f'transform:translate({x:.1f}px,{NOCK_Y:.1f}px);opacity:{op:.3f}'
intro('ok', arrow)
intro('acil', lambda t: f'transform:translateX({(min(tip(t) - 18, W + 400) if t >= T["release"] else 0):.1f}px)')
intro('iz', lambda t: f'opacity:{(1 - seg(t, T["text1"] + .2, T["text1"] + 1.4)) * (t >= T["release"]):.3f}', 30)
intro('islak', lambda t: f'opacity:{(1 - seg(t, T["text1"], T["text1"] + .9)) * (t >= T["release"]):.3f}', 30)
for i in range(4):
    o = 3 - i      # sağdan sola
    intro(f'g{i}', lambda t, o=o: f'opacity:{ease_out(seg(t, T["text1"] + o * .13, T["text1"] + .45 + o * .13)):.3f};transform:translateY({(1 - ease_out(seg(t, T["text1"] + o * .13, T["text1"] + .45 + o * .13))) * 10:.2f}px)', 30)

# --- bekleme döngüsü
loop('ipUL', lambda u: string_tf(nock_loop(u), 1))
loop('ipAL', lambda u: string_tf(nock_loop(u), -1))
loop('isik', lambda u: f'transform:translateX({pulse_x(u):.1f}px);opacity:{bump(u, L["release"] - .05, L["pulse1"] + .1):.3f}')
loop('bant', lambda u: f'transform:translateX({pulse_x(u):.1f}px)')
loop('parla', lambda u: f'opacity:{bump(u, L["release"] + .05, L["pulse1"] + .3):.3f}', 30)
for i in range(4):
    o = 3 - i
    loop(f'gp{i}', lambda u, o=o: f'opacity:{bump(u, L["glint0"] + o * .14, L["glint0"] + .6 + o * .14):.3f}', 30)

# çıkış: D, 22'lik piksel panel simgesinin kapladığı alana (x 3-18, y 1-21) oturur; çizgileri panel
# simgesinin kalınlığına (yay 120, ip 70) varır, sonra keskin piksel simgesine geçer.
# Kalın çizgili yayın sınırları (yay yolu birimi): x -65..547, y -42..760
def tray_tf(x, y, size):
    b = size / 22; q = 20 * b / 802; k = q / BS
    return x + 3 * b + 65 * q - k * BX, y + b + 760 * q - k * BY, k, b
DX, DY, DK, DB = tray_tf(TRAY['x'], TRAY['y'], TRAY['boyut'])
_ikon = open(os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'ikon', 'svg', 'yurt-ikon-panel-acik-22.svg'), encoding='utf-8').read()
PANEL22 = _ikon.split(' d="', 1)[1].split('"', 1)[0]

once = lambda name: f'{name} {INTRO}s linear 1 both'
cyc = lambda name: f'{name} {LOOP}s linear {INTRO}s infinite'
css.append(f"""
svg{{background:{BG}}}
.yay{{stroke-dasharray:1 1;animation:{once('yay')}}}
.ipU{{animation:{once('ipU')},{cyc('ipUL')}}} .ipA{{animation:{once('ipA')},{cyc('ipAL')}}} .ipO{{animation:{once('ipO')}}}
.ok{{opacity:0;animation:{once('ok')}}}
.acil{{transform:translateX({W + 400}px);animation:{once('acil')}}}
.iz{{opacity:0;animation:{once('iz')}}} .islak{{opacity:0;animation:{once('islak')}}}
{''.join(f'.g{i}{{animation:{once(f"g{i}")}}}' for i in range(4))}
.isik{{opacity:0;animation:{cyc('isik')}}} .bant{{animation:{cyc('bant')}}} .parla{{opacity:0;animation:{cyc('parla')}}}
{''.join(f'.gp{i}{{opacity:0;animation:{cyc(f"gp{i}")}}}' for i in range(4))}
svg{{--dx:{DX:.2f}px;--dy:{DY:.2f}px;--k:{DK:.5f};--px:{TRAY['x']}px;--py:{TRAY['y']}px;--pb:{DB:.4f}}}
.piksel{{opacity:0;transform:translate(var(--px),var(--py)) scale(var(--pb));transition:opacity .2s 1.28s}}
.cikis .piksel{{opacity:1}} .vektor{{transition:opacity .2s 1.28s}} .cikis .vektor{{opacity:0}}
.yazi{{transition:opacity .45s ease}} .cikis .yazi{{opacity:0}}
.ux,.uy,.us{{transition:transform 1.15s .2s}}
.ux{{transition-timing-function:cubic-bezier(.6,0,.3,1)}}
.uy{{transition-timing-function:cubic-bezier(.3,0,.45,1)}}
.us{{transition-timing-function:cubic-bezier(.55,0,.3,1)}}
.cikis .ux{{transform:translateX(var(--dx))}} .cikis .uy{{transform:translateY(var(--dy))}} .cikis .us{{transform:scale(var(--k))}}
.yay{{stroke-width:88px;transition:stroke-width .8s .55s ease-in-out}} .ipO{{stroke-width:30px;transition:stroke-width .8s .55s ease-in-out}}
.cikis .yay{{stroke-width:120px}} .cikis .ipO{{stroke-width:70px}}
.cikis .ipU{{animation:none;{string_tf(NOCK_DRAWN, 1)}}} .cikis .ipA{{animation:none;{string_tf(NOCK_DRAWN, -1)}}}
@media (prefers-reduced-motion: reduce){{
  *{{animation:none!important}}
  .ipU{{{string_tf(NOCK_DRAWN, 1)}}} .ipA{{{string_tf(NOCK_DRAWN, -1)}}}
}}""")

# ---------------- SVG ----------------
def letters(color):
    s = f'<g transform="translate({LX:.2f} {CY + 26 - 55 * TS:.2f}) scale({TS})" fill="{color}">'
    for x, d in LATIN: s += f'<path transform="translate({x} 55) scale(.06667 -.06667)" d="{d}"/>'
    return s + '</g>'
def gokturk(cls, extra=''):
    return f'<g transform="translate({GX:.2f} {GY:.2f}) scale({GS:.4f})" fill="{TURQ}"{extra}>' + ''.join(
        f'<g class="{cls}{i}"><path transform="translate({x} 57) scale(.06739 -.06739)" d="{d}"/></g>' for i, (x, d) in enumerate(GOKTURK)) + '</g>'
k = ARROW_LEN / 128
arrow_svg = f'''<g class="ok"><g transform="scale({k:.4f})">
  <path d="M-128 0H-12" stroke="{LIGHT}" stroke-width="4" stroke-linecap="round"/>
  <path d="M4 0-18-8-13 0-18 8Z" fill="{LIGHT}"/>
  <path d="M-124 0-138-11-104-2Z" fill="{RED}"/><path d="M-124 0-138 11-104 2Z" fill="{TURQ}"/></g></g>'''
svg = f'''<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {W} {H}" width="{W}" height="{H}" role="img" aria-label="Yurt" data-acilis="{INTRO}" data-cikis="{EXIT}">
<title>Yurt</title>
<defs>
  <clipPath id="acilim"><rect class="acil" x="-{W + 400}" y="0" width="{W + 400}" height="{H}"/></clipPath>
  <linearGradient id="bantr" x1="0" x2="1"><stop offset="0" stop-color="#fff" stop-opacity="0"/><stop offset=".75" stop-color="#fff" stop-opacity="1"/><stop offset="1" stop-color="#fff" stop-opacity="0"/></linearGradient>
  <mask id="isikbandi" maskUnits="userSpaceOnUse" x="0" y="0" width="{W}" height="{H}"><rect class="bant" x="-380" y="0" width="420" height="{H}" fill="url(#bantr)"/></mask>
  <filter id="parilti" x="-20%" y="-50%" width="140%" height="200%"><feGaussianBlur stdDeviation="14"/></filter>
  <filter id="hafif" x="-30%" y="-60%" width="160%" height="220%"><feGaussianBlur stdDeviation="9"/></filter>
  <filter id="harfisik" x="-60%" y="-60%" width="220%" height="220%"><feGaussianBlur stdDeviation="10"/></filter>
  <linearGradient id="izr" x1="0" x2="1"><stop offset="0" stop-color="{TURQ}" stop-opacity="0"/><stop offset=".35" stop-color="{TURQ}" stop-opacity=".55"/><stop offset="1" stop-color="{TURQ}" stop-opacity=".9"/></linearGradient>
  <linearGradient id="isikr" x1="0" x2="1"><stop offset="0" stop-color="{TURQ}" stop-opacity="0"/><stop offset=".8" stop-color="{TURQ}" stop-opacity=".8"/><stop offset="1" stop-color="#E8FBFF" stop-opacity="1"/></linearGradient>
</defs>
<style>{"".join(css)}</style>
<rect width="{W}" height="{H}" fill="{BG}"/>
<g class="all">
 <g class="yazi">
  <!-- açılış: okun izi -->
  <g class="iz" clip-path="url(#acilim)"><rect x="{TIP0 - 30:.1f}" y="{NOCK_Y - 3:.1f}" width="{W - TIP0 + 60:.1f}" height="6" fill="url(#izr)" filter="url(#parilti)"/>
    <rect x="{TIP0 - 30:.1f}" y="{NOCK_Y - 1:.1f}" width="{W - TIP0 + 60:.1f}" height="2" fill="url(#izr)"/></g>
  <!-- bekleme: okun yolundan geçen ışık -->
  <g class="isik"><rect x="-420" y="{NOCK_Y - 9:.1f}" width="420" height="18" fill="url(#isikr)" filter="url(#parilti)"/>
    <rect x="-300" y="{NOCK_Y - 2:.1f}" width="300" height="4" fill="url(#isikr)"/>
    <circle cx="0" cy="{NOCK_Y:.1f}" r="7" fill="#E8FBFF" filter="url(#hafif)"/></g>
  <!-- yazı: açılışta ıslak mürekkep parıltısı, beklemede ışığı yakalayan harfler -->
  <g class="islak" clip-path="url(#acilim)" filter="url(#parilti)">{letters(TURQ)}</g>
  <g class="parla" mask="url(#isikbandi)" filter="url(#parilti)">{letters(TURQ)}</g>
  <g clip-path="url(#acilim)">{letters(LIGHT)}</g>
  <g class="parla" mask="url(#isikbandi)" opacity=".0"><g opacity=".45">{letters('#7FD6EA')}</g></g>
  {gokturk('gp', ' filter="url(#harfisik)"')}
  {gokturk('g')}
  {arrow_svg}
 </g>
  <!-- yay; çıkışta panel simgesine uçar -->
  <g class="vektor"><g class="ux"><g class="uy"><g class="us"><g transform="translate({BX:.2f} {BY:.2f}) scale({BS:.5f} {-BS:.5f})" fill="none" stroke="{LIGHT}" stroke-linecap="round">
    <path class="yay" pathLength="1" d="{BOW_ARC}"/>
    <g class="ipO">
      <g transform="translate(172 18)"><path class="ipU" d="M0 0V341"/></g>
      <g transform="translate(172 700)"><path class="ipA" d="M0 0V-341"/></g>
    </g>
  </g></g></g></g></g>
  <path class="piksel" d="{PANEL22}" fill="{LIGHT}" shape-rendering="crispEdges"/>
</g>
</svg>
'''
# HTML: yurtHazir() çağrılınca açılışın ya da süren bekleme turunun bitmesi beklenir, sonra çıkış oynar.
# Deneme için: yurt-acilis.html?hazir=9  (9. saniyede hazır sayılır), &tepsi=20,4,24 ile hedef verilir
html = f'''<!doctype html>
<html lang="tr"><head><meta charset="utf-8"><title>Yurt açılış animasyonu</title>
<style>html,body{{margin:0;height:100%;background:{BG}}}body{{display:flex;align-items:center;justify-content:center;overflow:hidden}}svg{{width:100vw;height:100vh}}</style></head>
<body>
{svg.replace(f'width="{W}" height="{H}" role', 'preserveAspectRatio="xMidYMid meet" role')}<script>
const INTRO = {INTRO}, LOOP = {LOOP}, REST = {L['rest']}, EXIT = {EXIT}, BX = {BX:.3f}, BY = {BY:.3f}, BS = {BS:.6f};
const svg = document.querySelector('svg'), t0 = performance.now();
// D'nin uçacağı panel simgesi kutusu: sayfa pikseli cinsinden sol üst köşe ve kenar uzunluğu.
function hedefAyarla({{x, y, boyut}}) {{
  const m = svg.getScreenCTM().inverse(), p = new DOMPoint(x, y).matrixTransform(m), s = boyut * m.a;
  const b = s / 22, q = 20 * b / 802, k = q / BS, v = (n, d) => svg.style.setProperty(n, d);
  v('--dx', (p.x + 3 * b + 65 * q - k * BX) + 'px'); v('--dy', (p.y + b + 760 * q - k * BY) + 'px'); v('--k', k);
  v('--px', p.x + 'px'); v('--py', p.y + 'px'); v('--pb', b);
}}
// Sistem hazır olunca çağrılır. Açılış ya da bir bekleme turunun ortasındaysa onun bitmesini bekler.
// hedef verilmezse D, betikteki varsayılan yere (sağ üst köşe) uçar.
window.yurtHazir = (hedef) => new Promise(done => {{
  if (hedef) hedefAyarla(hedef);
  const t = (performance.now() - t0) / 1000;
  let wait = 0;
  if (t < INTRO) wait = INTRO - t;
  else {{ const u = (t - INTRO) % LOOP; if (u > .05 && u < REST) wait = REST - u; }}
  setTimeout(() => {{ svg.classList.add('cikis'); setTimeout(() => {{ document.dispatchEvent(new Event('yurt-bitti')); done(); }}, EXIT * 1000); }}, wait * 1000);
}});
const hazir = new URLSearchParams(location.search).get('hazir');
const tepsi = new URLSearchParams(location.search).get('tepsi');      // ?tepsi=x,y,boyut
const hedef = tepsi && (([x, y, boyut]) => ({{x, y, boyut}}))(tepsi.split(',').map(Number));
if (hazir) setTimeout(() => window.yurtHazir(hedef), +hazir * 1000);
</script></body></html>
'''
out = sys.argv[1] if len(sys.argv) > 1 else '.'
os.makedirs(out, exist_ok=True)
open(os.path.join(out, 'yurt-acilis.svg'), 'w', encoding='utf-8').write(svg)
open(os.path.join(out, 'yurt-acilis.html'), 'w', encoding='utf-8').write(html)
print(f'açılış {INTRO} sn (yazı {T["text0"]:.2f}-{T["text1"]:.2f}), bekleme turu {LOOP} sn, çıkış {EXIT} sn')

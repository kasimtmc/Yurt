import numpy as np
from PIL import Image, ImageDraw, ImageFilter
from scipy import ndimage as nd
y = np.asarray(Image.open('yurt.png').convert('RGB')).astype(np.float32)
b = np.asarray(Image.open('bos.png').convert('RGB')).astype(np.float32)
y_s = nd.gaussian_filter(y, (3, 3, 0)); b_s = nd.gaussian_filter(b, (3, 3, 0))
d = np.sqrt(((y_s - b_s) ** 2).sum(2))
s = 1.25
poly = [(520,262),(545,232),(700,232),(728,262),(780,300),(900,380),(975,450),(995,520),(1008,600),(1012,690),(940,700),(760,715),(560,715),(380,705),(190,690),(192,600),(205,520),(240,460),(330,380),(450,300)]
P = Image.new('L', (1920, 1080), 0); ImageDraw.Draw(P).polygon([(x*s, y*s) for x, y in poly], fill=255); P = np.asarray(P) > 0
yt = (d > 38) & P
yt = nd.binary_closing(yt, iterations=6); yt = nd.binary_fill_holes(yt); yt = nd.binary_opening(yt, iterations=3)
lab, n = nd.label(yt); sz = nd.sum(yt, lab, range(1, n+1)); yt = lab == (np.argmax(sz) + 1)
yt = nd.binary_fill_holes(yt)
yt = nd.binary_dilation(yt, iterations=2)
yurt = nd.gaussian_filter(yt.astype(np.float32), 2.0)
# duman: dikdörtgen içinde açıklaşan pikseller
R = np.zeros((1080, 1920), bool); R[int(50*s):int(300*s), int(580*s):int(676*s)] = True
lum = lambda a: a @ np.array([.299, .587, .114])
sm = (lum(y_s) - lum(b_s)) > 10
sm &= R & ~yt
sm = nd.binary_closing(sm, iterations=3)
smoke = nd.gaussian_filter(sm.astype(np.float32), 4) * 1.4
old = np.asarray(Image.open('../k2/img/maske.png').convert('RGB'))
out = np.dstack([old[..., 0], np.clip(smoke, 0, 1) * 255, yurt * 255]).astype(np.uint8)
Image.fromarray(out).save('../k2/img/maske.png')
Image.fromarray(out).save('../k2/img/maske.webp', lossless=True)
Image.fromarray((yurt*255).astype(np.uint8)).resize((960,540)).save('yurtmaske.png')
Image.fromarray((np.clip(smoke,0,1)*255).astype(np.uint8)).crop((680,0,900,420)).save('dumanmaske.png')
print('ok', yt.sum())

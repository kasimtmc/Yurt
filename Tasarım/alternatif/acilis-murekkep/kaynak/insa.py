import base64, sys
s = open('kaynak.html', encoding='utf-8').read()
for n in ['bozkir', 'yurt', 'maske']:
    s = s.replace('{{%s}}' % n, 'data:image/webp;base64,' + base64.b64encode(open(f'img/{n}.webp', 'rb').read()).decode())
open('kurulum-murekkep.html', 'w', encoding='utf-8').write(s)

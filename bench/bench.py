"""Token benchmark: the same brief, written by the same model, as mok, HTML + CSS, Tailwind and React.

python3 bench/bench.py            count the saved outputs in bench/outputs (exact Claude tokens, needs the `claude` command)
python3 bench/bench.py --write 2  write missing outputs first, 2 samples per brief and format

A sample only counts if every text from the brief (content.json) is in it. Set MODEL to change the writer (default sonnet).
"""
import glob, html, json, os, re, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
D = os.path.dirname(os.path.abspath(__file__)) + '/'
read = lambda f: open(f, encoding='utf8').read()
WEB = 'No comments, no prose, no code fences. Write compact, production-style code and avoid repetition. For photos use a CSS gradient. Icons: Lucide. '
CDN = 'Load lucide from https://unpkg.com/lucide@latest and use <i data-lucide="name">.'
FORMATS = {
    'mok': ('mok', read(D + '../PROMPT.md')),
    'tailwind': ('html', 'You build UI mocks as one complete HTML file styled with Tailwind CSS (https://cdn.jsdelivr.net/npm/@tailwindcss/browser@4). ' + WEB + CDN),
    'react': ('jsx', 'You build UI mocks as one React file (JSX) styled with Tailwind CSS classes, icons imported from lucide-react, charts drawn with inline SVG. Default-export the page. ' + WEB),
    'css': ('html', 'You build UI mocks as one complete HTML file with its CSS in a <style> tag. ' + WEB + CDN),
}
BRIEFS = ['dashboard', 'settings', 'food-app', 'banking', 'pricing']
CONTENT = json.loads(read(D + 'content.json'))

def claude(system, prompt, model):
    r = subprocess.run(['claude', '-p', '--model', model, '--tools', '', '--system-prompt', system, '--output-format', 'json'], input=prompt, capture_output=True, text=True, timeout=600)
    return json.loads(r.stdout)

def write(job):
    brief, fmt, i = job; ext, system = FORMATS[fmt]; f = f'{D}outputs/{brief}.{fmt}.{i}.{ext}'
    if os.path.exists(f): return
    d = claude(system, 'Build this mock with all of this content. If there are several screens, include them all.\n\n' + read(f'{D}briefs/{brief}.txt'), os.environ.get('MODEL', 'sonnet'))
    open(f, 'w', encoding='utf8').write(re.sub(r'^```\w*\n|\n```\s*$', '', d['result'].strip()) + '\n'); print('wrote', os.path.basename(f), f"{d['duration_ms'] / 1000:.0f} s")

def missing(f):
    t = re.sub(r'\{" "\}|</?(span|b|strong)\b[^>]*>|\*\*', '', html.unescape(read(f))); t = re.sub(r'\s+', ' ', t).lower()
    return [w for w in CONTENT[os.path.basename(f).split('.')[0]] if not any(x.lower() in t for x in w.split('|'))]

def size(text):  # what the API bills as input, so it is exact for Claude
    u = claude('Reply with only: ok', 'x\n' + text, 'haiku')['usage']; return u['input_tokens'] + u['cache_creation_input_tokens'] + u['cache_read_input_tokens']

if __name__ == '__main__':
    with ThreadPoolExecutor(8) as pool:
        if '--write' in sys.argv: list(pool.map(write, [(b, f, i) for i in range(1, int(sys.argv[-1]) + 1) for b in BRIEFS for f in FORMATS]))
        files = []
        for f in sorted(glob.glob(D + 'outputs/*')):
            m = missing(f)
            if len(m) > 1: print('left out, incomplete:', os.path.basename(f), m)  # one is allowed: React computes the total price
            else: files.append(f)
        base, *sizes = pool.map(size, [''] + [read(f) for f in files])
    n = {os.path.basename(f): s - base for f, s in zip(files, sizes)}; total = dict.fromkeys(FORMATS, 0)
    print('\n| Brief | ' + ' | '.join(FORMATS) + ' |\n|' + ' --- |' * (len(FORMATS) + 1))
    for b in BRIEFS:
        row = []
        for f in FORMATS: v = [s for k, s in n.items() if k.startswith(f'{b}.{f}.')]; a = sum(v) / len(v); total[f] += a; row.append(f'{a:,.0f}')
        print(f'| {b} | ' + ' | '.join(row) + ' |')
    print('| total | ' + ' | '.join(f"{t:,.0f} ({t / total['mok']:.1f}x)" for t in total.values()) + ' |')

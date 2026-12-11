#!/usr/bin/env python3
"""mc-fetch.py VERSION DIR : a minimal Minecraft game folder for `horizon-launcher prepare --minecraft DIR`:
the version's json, client jar and Linux libraries, from Mojang's public servers, each checked against its sha1.
No assets (the prepared game is silent: CI builds the mod, it doesn't play). Nothing here is redistributed."""
import hashlib, json, os, sys, urllib.request

def fetch(url, path, sha1):
    if os.path.isfile(path) and hashlib.sha1(open(path, 'rb').read()).hexdigest() == sha1:
        return
    os.makedirs(os.path.dirname(path), exist_ok=True)
    data = urllib.request.urlopen(url, timeout=120).read()
    if hashlib.sha1(data).hexdigest() != sha1:
        sys.exit(f'sha1 mismatch: {url}')
    with open(path, 'wb') as f:
        f.write(data)

def allowed(lib):
    ok = True
    for r in lib.get('rules', []):
        os_name = r.get('os', {}).get('name')
        if os_name is None or os_name == 'linux':
            ok = r['action'] == 'allow'
    return ok

version, root = sys.argv[1], sys.argv[2]
manifest = json.load(urllib.request.urlopen('https://piston-meta.mojang.com/mc/game/version_manifest_v2.json', timeout=60))
entry = next(v for v in manifest['versions'] if v['id'] == version)
vdir = os.path.join(root, 'versions', version)
fetch(entry['url'], os.path.join(vdir, version + '.json'), entry['sha1'])
meta = json.load(open(os.path.join(vdir, version + '.json')))
client = meta['downloads']['client']
fetch(client['url'], os.path.join(vdir, version + '.jar'), client['sha1'])
n = 0
for lib in meta['libraries']:
    art = lib.get('downloads', {}).get('artifact')
    if art and allowed(lib):
        fetch(art['url'], os.path.join(root, 'libraries', art['path']), art['sha1'])
        n += 1
print(f'{version}: client jar and {n} libraries in {root}')

#!/usr/bin/env python3
"""report.py RESULTS_DIR BADGES_DIR : the run's summary (Markdown, to stdout) and one shields.io endpoint badge per
role (BADGES_DIR/<role>.json). RESULTS_DIR holds, for each checked build (in a folder of its own, at any depth), result.json (compat.sh) and
roles.txt (`pinned release nightly`, the roles that build stood for)."""
import json, os, sys

results, badges = sys.argv[1], sys.argv[2]
os.makedirs(badges, exist_ok=True)
LABEL = {'pinned': 'pinned Horizon', 'release': 'Horizon release', 'nightly': 'Horizon nightly'}
ORDER = ['pinned', 'release', 'nightly']
rows = []
# One folder per build, or the files right in RESULTS_DIR when download-artifact got a single artifact.
for path in sorted(p for p, _, files in os.walk(results) if 'result.json' in files):
    try:
        r = json.load(open(os.path.join(path, 'result.json')))
        roles = open(os.path.join(path, 'roles.txt')).read().split()
    except OSError:
        continue
    rows.append((min(ORDER.index(x) for x in roles if x in ORDER), roles, r))
rows.sort(key=lambda x: x[0])

print('## Horizon compatibility\n')
print('Each build: the mod re-pinned to it, its mixins applied and compiled against the prebuilt game, '
      'as the launcher builds it for a player.\n')
print('| Role | Horizon build | Minecraft | Result |')
print('|---|---|---|---|')
for _, roles, r in rows:
    commit = r['commit']
    link = f"[`{r['tag']}`](https://github.com/horizon-rust/horizon/commit/{commit})" if commit else f"`{r['tag']}`"
    result = f"✅ builds ({r['patched']})" if r['ok'] else f"❌ {r['error'] or 'does not build'}"
    print(f"| {', '.join(roles)} | {link} | {r['minecraft']} | {result.replace('|', '/')} |")
    short = r['tag'].rsplit('-', 1)[-1] if r['tag'].startswith('nightly-') else r['tag']
    for role in roles:
        json.dump({'schemaVersion': 1, 'label': LABEL.get(role, role),
                   'message': f"{short} {'compatible' if r['ok'] else 'incompatible'}",
                   'color': 'brightgreen' if r['ok'] else 'red'},
                  open(os.path.join(badges, f'{role}.json'), 'w'))
if not rows:
    print('| – | – | – | no build was checked |')

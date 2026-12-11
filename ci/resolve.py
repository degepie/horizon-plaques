#!/usr/bin/env python3
"""resolve.py VERSIONS_JSON MANIFEST : the Horizon builds CI checks the mod against, as a GitHub Actions matrix.

VERSIONS_JSON is `horizon-launcher versions --json` (newest first). Three roles: `pinned` (the build
`[native] horizon` in MANIFEST names), `release` (the newest build not marked pre-release) and `nightly` (the
newest build). Builds named by more than one role are checked once. Prints {"include": [{tag, commit, roles}]}.
"""
import json, re, sys, tomllib

versions = [v for v in json.load(open(sys.argv[1])) if v.get('available_here', True)]
pin = tomllib.load(open(sys.argv[2], 'rb'))['native']['horizon']

def commit(v):
    m = re.search(r'\b([0-9a-f]{7,40})\b', v['name']) or re.search(r'-([0-9a-f]{7,40})$', v['tag'])
    return m.group(1) if m else ''

picked = {}
def add(role, v):
    if v is None:
        return
    entry = picked.setdefault(v['tag'], {'tag': v['tag'], 'commit': commit(v), 'roles': []})
    entry['roles'].append(role)

add('pinned', next((v for v in versions if commit(v) and pin.startswith(commit(v))), None))
add('release', next((v for v in versions if not v.get('prerelease')), None))
add('nightly', versions[0] if versions else None)
for e in picked.values():
    e['roles'] = ' '.join(e['roles'])
print(json.dumps({'include': list(picked.values())}))

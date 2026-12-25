"""Host-agnostic macOS bundle metadata and ad-hoc signing helper; mutation restricted to owned copies."""
import json, os, plistlib, subprocess, sys, tempfile
from pathlib import Path

def loads_plist(raw):
    try:
        return plistlib.loads(raw)
    except plistlib.InvalidFileException:
        return plistlib.loads(raw, fmt=plistlib.FMT_XML)

def load(path):
    return loads_plist(path.read_bytes())

def described(app):
    info = load(app / 'Contents/Info.plist')
    executable = app / 'Contents/MacOS' / info['CFBundleExecutable']
    if not executable.resolve().is_relative_to(app): raise RuntimeError('Executable escapes app')
    arches = subprocess.check_output(['/usr/bin/lipo', '-archs', str(executable)], text=True).split()
    if 'arm64' not in arches: raise RuntimeError('Unsupported: target has no arm64 slice')
    ent = subprocess.run(['/usr/bin/codesign', '-d', '--entitlements', ':-', str(app)], capture_output=True)
    entitlements = loads_plist(ent.stdout) if ent.stdout.strip() else {}
    allowed = set(); nested = []; visited = set()
    def add(p):
        if not p.exists() and not p.is_symlink(): raise RuntimeError('Missing sealed resource: ' + str(p.relative_to(app)))
        if p.is_symlink() and not p.resolve().is_relative_to(app): raise RuntimeError('Unsupported: sealed symlink leaves source bundle')
        allowed.add(str(p.relative_to(app / 'Contents')))
    def collect(bundle):
        resolved = bundle.resolve()
        if resolved in visited: return
        visited.add(resolved)
        if (bundle / 'Contents').is_dir(): base = bundle / 'Contents'; info_path = base / 'Info.plist'
        elif bundle.suffix == '.framework':
            base = (bundle / 'Versions/Current').resolve() if (bundle / 'Versions/Current').exists() else bundle
            info_path = base / 'Resources/Info.plist'
            for directory in [bundle, bundle / 'Versions']:
                if directory.is_dir():
                    for child in directory.iterdir():
                        if child.is_symlink(): add(child)
        else: base = bundle; info_path = base / 'Info.plist'
        seal_path = base / '_CodeSignature/CodeResources'
        if not seal_path.is_file(): raise RuntimeError('Unsupported: code bundle has no resource seal: ' + str(bundle.relative_to(app)))
        local_info = load(info_path); add(info_path); add(seal_path)
        if local_info.get('CFBundleExecutable'):
            exe = base / 'MacOS' / local_info['CFBundleExecutable'] if (base / 'MacOS').is_dir() else base / local_info['CFBundleExecutable']
            add(exe)
        elif (base / 'MacOS').is_dir():
            candidates = [p for p in (base / 'MacOS').iterdir() if p.is_file() and os.access(p, os.X_OK)]
            if len(candidates) != 1: raise RuntimeError('Unsupported: ambiguous nested executable')
            add(candidates[0])
        if (base / 'PkgInfo').is_file(): add(base / 'PkgInfo')
        for sidecar in (base / '_CodeSignature').iterdir():
            if sidecar.is_file(): add(sidecar)
        seal = load(seal_path)
        for name, value in seal.get('files2', seal.get('files', {})).items():
            relative = Path(name)
            if relative.is_absolute() or '..' in relative.parts: raise RuntimeError('Unsupported: invalid sealed resource path')
            p = base / relative
            if not p.exists() and not p.is_symlink() and isinstance(value, dict) and value.get('optional'): continue
            if isinstance(value, dict) and 'cdhash' in value and p.is_dir(): nested.append(str(p.relative_to(app / 'Contents'))); collect(p)
            else: add(p)
    collect(app)
    return {
        'info': {
            'CFBundleExecutable': info['CFBundleExecutable'],
            'CFBundleIdentifier': info.get('CFBundleIdentifier', ''),
            'CFBundleShortVersionString': info.get('CFBundleShortVersionString', info.get('CFBundleVersion', 'unknown')),
        },
        'sandboxed': bool(entitlements.get('com.apple.security.app-sandbox')),
        'sealed': sorted(allowed),
        'nested': nested,
    }

def owned(app):
    marker = app.parent / 'ownership.json'
    if not marker.is_file(): raise RuntimeError('Missing artifact ownership')
    value = json.loads(marker.read_text())
    if value.get('app') != str(app) or value.get('owner') != 'injectra.preparation.v1' or Path(value['source_app']).resolve() == app:
        raise RuntimeError('Invalid artifact ownership')
    for p in app.rglob('*'):
        if p.is_symlink() and not p.resolve().is_relative_to(app): raise RuntimeError('Symlink escapes artifact')
    return value

def sign(path, app, data_mode):
    cmd = ['/usr/bin/codesign', '--force', '--sign', '-', '--timestamp=none']
    tmp = None
    if path.suffix in ('.app', '.xpc') or path.parent.name == 'MacOS':
        r = subprocess.run(['/usr/bin/codesign', '-d', '--entitlements', ':-', str(path)], capture_output=True)
        ent = loads_plist(r.stdout) if r.stdout.strip() else {}
        if data_mode == 'isolated':
            for name in ['com.apple.security.application-groups', 'keychain-access-groups', 'com.apple.application-identifier', 'com.apple.developer.team-identifier', 'com.apple.developer.associated-domains']:
                ent.pop(name, None)
        ent.pop('get-task-allow', None); ent.pop('com.apple.security.get-task-allow', None)
        ent['com.apple.security.cs.disable-library-validation'] = True
        tmp = tempfile.NamedTemporaryFile(dir=app.parent, suffix='.plist'); tmp.write(plistlib.dumps(ent)); tmp.flush()
        cmd += ['--preserve-metadata=identifier,flags', '--entitlements', tmp.name]
    else: cmd += ['--preserve-metadata=identifier,entitlements,flags']
    r = subprocess.run(cmd + [str(path)], capture_output=True, text=True)
    if tmp: tmp.close()
    if r.returncode: raise RuntimeError('Signing failed for ' + str(path.relative_to(app)) + ': ' + r.stderr)

try:
    op = sys.argv[1]; app = Path(sys.argv[2]).resolve()
    if op == 'describe': result = described(app)
    elif op == 'finalize':
        meta = owned(app); mode = meta['data_mode']; info = load(app / 'Contents/Info.plist')
        req = json.load(sys.stdin)
        if mode == 'isolated': info['CFBundleIdentifier'] = 'org.injectra.development.' + meta['id'].replace('-', '')
        info['CFBundleDisplayName'] = info.get('CFBundleDisplayName', info.get('CFBundleName', 'App')) + ' - Injectra'
        for key, value in (req.get('plist_updates') or {}).items():
            info[key] = value
        with (app / 'Contents/Info.plist').open('wb') as f: plistlib.dump(info, f)
        signed_nested = []
        if req.get('sign_nested_apps'):
            framework_dir = app / 'Contents/Frameworks'
            for p in sorted(framework_dir.glob('*.app')):
                sign(p, app, mode); signed_nested.append(str(p.relative_to(app)))
        for rel in (req.get('extra_sign_paths') or []):
            target = (app / rel).resolve()
            if not target.is_relative_to(app): raise RuntimeError('Extra sign path escapes artifact')
            sign(target, app, mode)
        sign(app, app, mode)
        r = subprocess.run(['/usr/bin/codesign', '--verify', '--deep', '--strict', str(app)], capture_output=True, text=True)
        if r.returncode: raise RuntimeError('Derived signature validation failed: ' + r.stderr)
        result = {'signed_nested': signed_nested, 'signature_valid': True, 'library_validation_exception': True}
    else: raise RuntimeError('Unknown platform operation')
    print(json.dumps({'ok': True, 'value': result}))
except Exception as e:
    print(json.dumps({'ok': False, 'kind': 'Unsupported' if str(e).startswith('Unsupported:') else 'Prepare', 'message': str(e)})); sys.exit(1)

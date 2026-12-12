"""Publish only the tested bytes attached to the candidate draft. Run from repo root."""
import hashlib
import json
from pathlib import Path
import re
import subprocess as sp
import sys
import tempfile


def gh(*args):
    return sp.check_output(['gh', *args], text=True).strip()


def digest(file):
    return hashlib.sha256(file.read_bytes()).hexdigest()


def release(tag, dest):
    if not re.fullmatch(r'v\d+\.\d+\.\d+-[1-9]\d*', tag):
        raise SystemExit('Expected vX.Y.Z-N')
    version, revision = tag[1:].split('-')
    content = Path('site/content/releases') / tag
    plan = json.loads((content / 'release-input.json').read_text())
    sha = sp.check_output(['git', 'rev-list', '-1', tag], text=True).strip()
    if f'version = "{version}"' not in sp.check_output(['git','show',f'{tag}:crates/settings/Cargo.toml'],text=True):
        raise SystemExit('Wrong app version')
    pkgbuild = sp.check_output(['git','show',f'{tag}:packaging/arch/PKGBUILD'],text=True)
    if f'pkgrel={revision}\n' not in pkgbuild or f'pkgver={version}\n' not in pkgbuild:
        raise SystemExit('Wrong package version')
    info = json.loads(gh('release','view',tag,'--json','assets,isDraft,isPrerelease'))
    packages = plan['packages']
    if plan.get('pilot') and tag != 'v0.4.1-1':
        raise SystemExit('Only the first Arch release is a pilot')
    if len({(p['format'], p['arch']) for p in packages}) != len(packages):
        raise SystemExit('Duplicate package key')
    if info['isPrerelease']:
        raise SystemExit('The stable catalog excludes prereleases')
    formats = {p['format'] for p in packages}
    if formats != ({'arch'} if plan.get('pilot') else {'arch','rpm','deb','appimage'}):
        raise SystemExit('Incomplete platform set')
    files = []
    for package in packages:
        name = package['fileName']
        if not re.fullmatch('[a-zA-Z0-9._-]+',name) or tag[1:] not in name:
            raise SystemExit('Invalid package name')
        if not package['compatibility'] or not all(c['image'] == c['runtime'] for c in package['compatibility']):
            raise SystemExit('Missing target verification')
        gh('release','download',tag,'-p',name,'-D',str(dest))
        file = dest/name
        if digest(file) != package['sha256']:
            raise SystemExit('Candidate changed since testing')
        fmt = package['format']
        package.update(bytes=file.stat().st_size, assetKey=f"{fmt}-{package['arch']}",
                       installPageId=f'install/{fmt}',status='available')
        files.append(file)
    if not info['isDraft']:
        print('Already published, package hashes match')
        return
    archive = dest / f'starr-keymapper-{tag[1:]}-source.tar.gz'
    sp.run(['git','archive','--format=tar.gz','--prefix=starr-keymapper-'+tag[1:]+'/',
            '-o',str(archive),sha,'Cargo.toml','Cargo.lock','crates','integration','assets/icons',
            'packaging','LICENSE','README.md','README.en.md'],check=True)
    sums = dest / 'SHA256SUMS'
    sums.write_text(''.join(f'{digest(f)}  {f.name}\n' for f in [*files,archive]))
    notes = [content / f'notes.{lang}.md' for lang in ('ru','en')]
    manifest = dest/'release.json'
    manifest.write_text(json.dumps(dict(schemaVersion=1,tag=tag,version=version,revision=int(revision),
        sourceCommit=sha,packages=packages,sourceArchive=archive.name,checksums=sums.name,
        notes=dict(ru=notes[0].name,en=notes[1].name)),indent=2))
    body = dest / 'body.md'
    body.write_text(' · '.join(dict.fromkeys(c['distribution'] for p in packages for c in p['compatibility']))+
                    ' · x86_64 · KDE Plasma / Wayland\n\n'+'\n\n---\n\n'.join(f.read_text() for f in notes))
    supplemental = [archive,sums,manifest,*notes]
    expected = {p.name for p in files + supplemental}
    if {a['name'] for a in info['assets']} - expected:
        raise SystemExit('Unexpected attachments')
    gh('release','upload',tag,*map(str,supplemental),'--clobber')
    uploaded = json.loads(gh('release','view',tag,'--json','assets'))['assets']
    if {a['name']:a['digest'] for a in uploaded} != {p.name:'sha256:'+digest(p) for p in files+supplemental}:
        raise SystemExit('GitHub attachment mismatch')
    gh('release','edit',tag,'--notes-file',str(body),'--draft=false','--prerelease=false','--latest')


if __name__ == '__main__':
    with tempfile.TemporaryDirectory() as folder:
        release(sys.argv[1], Path(folder))

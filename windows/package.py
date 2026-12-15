#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Build a relocatable private Windows x64 distribution from a vendored BAASH tree."""
import argparse
import concurrent.futures
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tarfile
import tomllib
import zipfile

src = Path(__file__).resolve().parents[1]
lock = json.loads((src / 'windows/msys2.json').read_text())
url = 'https://repo.msys2.org/msys/x86_64/'

def digest(path):
    with path.open('rb') as f:
        return hashlib.file_digest(f, 'sha256').hexdigest()

def fetch(record):
    name, expected, _ = record
    path = cache / name
    if not path.exists():
        if args.offline:
            raise FileNotFoundError(path)
        temp = path.with_suffix('.partial')
        subprocess.run(['curl.exe','--retry','3','-fsSL',url+name,'-o',temp],check=True)
        if digest(temp) != expected:
            raise ValueError(name)
        temp.replace(path)
    if digest(path) != expected:
        raise ValueError("Unexpected package hash: "+name)

def include(f):
    n = f.name
    if n.startswith(('usr/share/locale/', 'usr/share/man/', 'usr/share/info/',
                     'usr/share/gtk-doc/', 'usr/share/git-gui/', 'usr/share/gitk/',
                     'usr/share/gitweb/', 'usr/include/', 'usr/lib/pkgconfig/',
                     'etc/skel/', 'usr/share/libalpm/', 'usr/share/doc/cygwin-')):
        return False
    if n in ('usr/bin/sshd.exe','etc/ssh/sshd_config','etc/ssh/moduli'):
        return False
    if '/terminfo/' in n:
        return Path(n).name.startswith(('xterm','screen','tmux','rxvt','linux','ansi','cygwin','vt','dumb','msys','mintty','alacritty','foot','wezterm'))
    # Git dispatches built-in subcommands internally. Avoid ~600 MB
    # of duplicate hard links on systems extracting the ZIP as files.
    if n.startswith('usr/lib/git-core/') and f.linkname == 'usr/bin/git-receive-pack.exe':
        return False
    return True

def extract(root, kind):
    root.mkdir(parents=True, exist_ok=False)
    links = []
    for name, _, _ in lock[kind].values():
        with tarfile.open(cache / name) as package:
            for f in package:
                if not f.name.startswith(('etc/','usr/','var/')) or f.isdir():
                    continue
                if kind == 'run' and not include(f):
                    continue
                path = root / f.name
                if not path.resolve().is_relative_to(root):
                    raise ValueError(f.name)
                path.parent.mkdir(parents=True,exist_ok=True)
                if f.islnk() or f.issym():
                    base = root if f.islnk() or f.linkname.startswith('/') else path.parent
                    target = (base / f.linkname.lstrip('/')).resolve()
                    if not target.is_relative_to(root):
                        raise ValueError(f.linkname)
                    links.append((path,target))
                elif f.isfile():
                    with path.open('wb') as out:
                        shutil.copyfileobj(package.extractfile(f),out)
    for path,target in links:
        if target.is_file() and not path.exists():
            shutil.copyfile(target,path)
    for sub in ('tmp','var/tmp','dev','home'):
        (root/sub).mkdir(parents=True,exist_ok=True)
    (root/'etc/fstab').write_bytes(b'none / cygdrive binary,posix=0,acl,user 0 0\n')

def msys(root, command):
    env = {k:os.environ[k] for k in ('SystemRoot','COMSPEC','WINDIR','USERNAME','TMP','TEMP','USERPROFILE')}
    env.update(PATH=str(root/'usr/bin')+';'+env['SystemRoot']+'\\System32',
               HOME='/home/build', MSYS='winsymlinks:sys', LC_ALL='C.UTF-8',
               CARGO_HOME='/src/.cargo', CARGO_NET_OFFLINE='true')
    subprocess.run([root/'usr/bin/bash.exe','--noprofile','--norc','-ec',command],
                   cwd=root,env=env,check=True)

def copy_source():
    def ignored(directory,names):
        # Some vendored crates have source modules named target.
        omit = {'.git','__pycache__'}
        if Path(directory) == src/'engine':
            omit.add('target')
        return omit.intersection(names)
    shutil.copytree(src,sdk/'src',ignore=ignored)

def build():
    if not (src/'vendor').is_dir() or not (src/'.cargo/config.toml').exists():
        raise SystemExit("Use the vendored BAASH source archive")
    extract(sdk,'build')
    (sdk/'home/build').mkdir()
    copy_source()
    msys(sdk,'''mkdir /build
cd /build
gcc -Os -fno-stack-protector -nostdlib -Wl,-e,start -s /src/windows/launch.c -lkernel32 -o launcher.exe
CPPFLAGS=-I/usr/include/ncursesw CFLAGS="-O2 -std=gnu17" /src/configure --prefix=/usr --disable-nls --without-bash-malloc --disable-rpath
make -j8 baash.exe
strip -o packed.exe baash.exe
''')

def notices():
    licenses = dst/'licenses'
    licenses.mkdir()
    shutil.copyfile(src/'windows/msys2.json',licenses/'msys2.json')
    (licenses/'MSYS2.txt').write_text('Pinned MSYS2 packages. Individual notices in usr/share/licenses and usr/share/doc.\n'
        'Package index https://packages.msys2.org/ and source packages https://repo.msys2.org/msys/sources/\n\n'
        +''.join(f'{url}{name}\n{license}\n{sha}\n\n' for name,sha,license in lock['run'].values()),encoding='utf-8')
    for pkg in tomllib.loads((src/'engine/Cargo.lock').read_text())['package']:
        if 'source' not in pkg:
            continue
        name = f"{pkg['name']}-{pkg['version']}"
        folder = src/'vendor'/name
        meta = tomllib.loads((folder/'Cargo.toml').read_text(encoding='utf-8'))['package']
        out = licenses/name
        out.mkdir()
        (out/'NOTICE').write_text('\n'.join((name,meta.get('license',''),meta.get('repository','')))+'\n',encoding='utf-8')
        for f in folder.rglob('*'):
            if f.is_file() and f.name.lower().startswith(('license','copying','notice','copyright','authors')):
                to = out/f.relative_to(folder)
                to.parent.mkdir(parents=True,exist_ok=True)
                shutil.copyfile(f,to)

def stage():
    extract(dst,'run')
    # OpenSSH uses getpwuid(), whereas Bash expands ~ from HOME. Keep both
    # rooted in the user's profile, including when a portable folder moves.
    with (dst/'etc/nsswitch.conf').open('x',encoding='ascii',newline='\n') as config:
        config.write('# Use the same home as the BAASH Windows launcher.\ndb_home: env windows\n')
    msys(dst,'sh /usr/bin/update-ca-trust; test -s /usr/ssl/certs/ca-bundle.crt')
    shutil.copyfile(sdk/'build/launcher.exe',dst/'baash.exe')
    shutil.copyfile(sdk/'build/packed.exe',dst/'usr/bin/baash.exe')
    for sub in ('docs','brand','examples/script','editors','interactive/fixtures'):
        shutil.copytree(src/sub,dst/sub)
    for sub in ('COPYING','AUTHORS','README','README.md','CONTRIBUTING.md','REVISION','engine/Cargo.lock',
                'engine/tests/core.rs','interactive/project.ps1','interactive/project.bash','interactive/demo.sh'):
        (dst/sub).parent.mkdir(exist_ok=True,parents=True)
        shutil.copyfile(src/sub,dst/sub)
    shutil.copyfile(src/'docs/WINDOWS.md',dst/'Start here.md')
    notices()

def check_imports():
    """Check all bundled PE files, including optional Perl modules."""
    system = Path(os.environ["SystemRoot"])/"System32"
    tools = sdk/'usr/bin'
    env = dict(os.environ, PATH=str(tools)+';'+str(system))
    available = {p.name.lower() for folder in (system,dst/'usr/bin') for p in folder.iterdir()}
    paths = sorted(p for p in dst.rglob('*') if p.suffix.lower() in ('.exe','.dll'))
    missing = set()
    for start in range(0,len(paths),60):
        # Relative paths keep the command line below the Windows limit.
        batch = [p.relative_to(dst).as_posix() for p in paths[start:start+60]]
        result = subprocess.run([tools/'objdump.exe','-p',*batch], cwd=dst, env=env,
                                stdout=subprocess.PIPE, check=True)
        for line in result.stdout.decode(errors='replace').splitlines():
            if 'file format' in line:
                current = line.split(':',1)[0]
            if 'DLL Name:' in line:
                dll = line.partition('DLL Name:')[2].strip().lower()
                if dll not in available and not dll.startswith(('api-ms-win-','ext-ms-win-')):
                    missing.add((current,dll))
    if missing:
        raise ValueError(f'Missing runtime dependencies: {sorted(missing)}')
    print(f'Checked imports of {len(paths)} Windows binaries')

def archive():
    dest = dst.with_suffix('.zip')
    files = sorted(p for p in dst.rglob('*') if p.is_file() and p != dst/'SHA256SUMS')
    sums = dst/'SHA256SUMS'
    with sums.open('w',encoding='utf-8',newline='\n') as out:
        for f in files:
            out.write(f'{digest(f)}  {f.relative_to(dst).as_posix()}\n')
    with zipfile.ZipFile(dest,'x',zipfile.ZIP_DEFLATED,compresslevel=6) as z:
        for name in ('tmp','var/tmp','dev','home'):
            z.mkdir('BAASH/'+name+'/')
        for f in files+[sums]:
            z.write(f,'BAASH/'+f.relative_to(dst).as_posix())
    print(digest(dest),dest.name)

if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('workspace',type=Path)
    parser.add_argument('--offline',action='store_true')
    parser.add_argument('--stage-only',action='store_true',help='Use existing SDK outputs')
    parser.add_argument('--archive-only',action='store_true',help='Archive a validated staging tree')
    args=parser.parse_args()
    base=args.workspace.resolve()
    if base.is_relative_to(src):
        raise SystemExit("Choose a workspace outside the source tree")
    cache, sdk, dst = base/'cache',base/'m',base/'BAASH'
    cache.mkdir(parents=True,exist_ok=True)
    if not args.archive_only:
        packages=lock['run'] if args.stage_only else (lock['build'] | lock['run'])
        with concurrent.futures.ThreadPoolExecutor(6) as workers:
            list(workers.map(fetch,packages.values()))
        if not args.stage_only:
            build()
        stage()
        check_imports()
        subprocess.run([sys.executable,src/'windows/check.py',dst],check=True)
    archive()

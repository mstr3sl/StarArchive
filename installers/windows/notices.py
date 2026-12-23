"""Generate third-party inventory using Cargo metadata, npm lock and NuGet SDK."""
import json,sys,zipfile
from pathlib import Path
deps=json.loads(Path(sys.argv[1]).read_text(encoding='utf-8-sig'))
notices={}
inventory=[]
def include(name,version,license,folder):
    ref=f'{name} {version}'
    inventory.append(f'{ref}  {license}')
    for f in folder.iterdir():
        if f.is_file() and f.name.lower().startswith(('license','copying','notice','copyright','licence')):
            text=f.read_text(errors="replace",encoding="utf-8").strip()
            if text:notices.setdefault(text,[]).append(ref)
for p in deps['packages']:
    if p['source']:include(p['name'],p['version'],p['license'],Path(p['manifest_path']).parent)
for name,p in json.loads(Path('desktop/package-lock.json').read_text())['packages'].items():
    if not name or p.get('dev'):continue
    folder=Path('desktop')/name
    if folder.is_dir():include(name.replace('node_modules/',''),p['version'],p.get('license',''),folder)
with open('NOTICES.txt','w',encoding='utf-8') as out:
    print('StarArchive Windows dependency inventory, including build tools\n',file=out)
    print('\n'.join(sorted(inventory)),file=out)
    with zipfile.ZipFile(sys.argv[2]) as f:
        for n in ['LICENSE.txt','NOTICE.txt']:
            print('\nMicrosoft WebView2Loader 1.0.3800.47\n',f.read(n).decode('utf-8-sig',errors='replace'),file=out)
    for text,refs in notices.items():
        print('\n\n'+'-'*70+'\n'+', '.join(refs)+'\n\n'+text,file=out)


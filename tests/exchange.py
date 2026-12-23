"""Cross-OS exchange test run in CI. Pass produce/consume and the fixture folder."""
from pathlib import Path
import os, sys, subprocess
mode,folder=sys.argv[1:]
base=Path(folder)
star=str(Path('target/release/star'+('.exe' if os.name=='nt' else '')).resolve())
def run(*args):subprocess.run([star,*args,'--password-stdin'],input=b'public CI test vector only\n',check=True)
expected='Across platforms \u2605\n'.encode()*75000
if mode=='produce':
    base.mkdir(exist_ok=True)
    src=Path('corpus')
    src.mkdir()
    (src/'empty').mkdir()
    (src/'星.bin').write_bytes(expected)
    run('create',base/(os.environ.get('RUNNER_OS',sys.platform)+'.star'),src,'--solid')
else:
    fixtures=list(base.glob('*.star'))
    assert len(fixtures)>=3
    for f in fixtures:
        out=Path('roundtrip')/f.stem
        run('extract',f,'--output',out)
        assert (out/'corpus/empty').is_dir()
        assert (out/'corpus/星.bin').read_bytes()==expected


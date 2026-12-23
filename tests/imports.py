"""Run with Python 3, zstandard, a star executable and 7za executable."""
from pathlib import Path
import sys, subprocess, tempfile, gzip, bz2, lzma, tarfile, zipfile, zstandard, io, os
star,seven=[str(Path(x).resolve()) for x in sys.argv[1:3]]
with tempfile.TemporaryDirectory() as tmp:
    root=Path(tmp)
    data='Unicode payload ø 中\n'.encode()*13000
    (root/'sample').write_bytes(data)
    for ext,encode in [('gz',gzip.compress),('bz2',bz2.compress),('xz',lzma.compress),('zst',zstandard.ZstdCompressor().compress)]:
        (root/('sample.'+ext)).write_bytes(encode(data))
    for ext in ['gz','xz']:
        with tarfile.open(root/('sample.tar.'+ext),'w:'+ext) as t:t.add(root/'sample',arcname='sample')
    subprocess.run([seven,'a','sample.7z','sample'],cwd=root,check=True,stdout=subprocess.DEVNULL)
    for p in root.glob('sample.*'):
        dest=root/(p.name+'-out')
        subprocess.run([star,'extract',p,'--output',dest],check=True)
        assert (dest/'sample').read_bytes()==data
    for i,name in enumerate(['../escape','C:/escape','x:stream','NUL.txt','/escape']):
        with zipfile.ZipFile(root/'evil.zip','w') as z:z.writestr(name,data)
        assert subprocess.run([star,'extract',root/'evil.zip','--output',root/'out']).returncode!=0
    for kind in (tarfile.SYMTYPE,tarfile.LNKTYPE):
        with tarfile.open(root/'link.tar','w') as t:
            e=tarfile.TarInfo('link');e.type=kind;e.linkname='../outside';t.addfile(e)
        assert subprocess.run([star,'extract',root/'link.tar']).returncode!=0
    print("Import and rejection checks passed")


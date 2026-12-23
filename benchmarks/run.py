"""python run.py path/to/star path/to/7za (pip install psutil zstandard)"""
from pathlib import Path
import os, time, tempfile, subprocess, sys, psutil, random, hashlib

if sys.argv[1] == 'zstd':
    import zstandard as z
    if sys.argv[2]=='c':
        with open('data','rb') as src, open('data.zst','wb') as dest:
            z.ZstdCompressor(level=4).copy_stream(src,dest)
    else:
        with open('data.zst','rb') as src, open('out/data','wb') as dest:
            z.ZstdDecompressor().copy_stream(src,dest)
    sys.exit()

def run(cmd,stdin=None):
    t=time.perf_counter()
    p=subprocess.Popen(cmd,stdin=subprocess.PIPE,stdout=subprocess.DEVNULL)
    if stdin:p.stdin.write(stdin)
    p.stdin.close()
    peak=0
    proc=psutil.Process(p.pid)
    while p.poll() is None:
        try:
            mem=proc.memory_info()
            peak=max(peak,getattr(mem,'peak_wset',mem.rss))
        except psutil.NoSuchProcess:break
        time.sleep(.003)
    assert p.wait()==0
    return round(time.perf_counter()-t,3),round(peak/2**20,1)

star,seven=map(os.path.abspath,sys.argv[1:3])
z=[sys.executable,os.path.abspath(__file__),'zstd']
with tempfile.TemporaryDirectory() as tmp:
    os.chdir(tmp)
    rng=random.Random(776)
    with open('data','wb') as f:
        for i in range(8192):
            f.write(rng.randbytes(2048)+b'stararchive|0123456789|'.ljust(32)*192)
    def digest(p):return hashlib.sha256(Path(p).read_bytes()).digest()
    src=digest('data')
    print('64 MiB synthetic input. Time (s), peak working set (MiB), output bytes')
    Path('out').mkdir()
    for path,c,d in [
      ('data.star',[star,'create','data.star','data'],[star,'extract','data.star','--output','out']),
      ('data.7z',[seven,'a','data.7z','data'],[seven,'x','data.7z','-oout']),
      ('data.zst',z+['c'],z+['d'])]:
        print(path,run(c),run(d),os.stat(path).st_size)
        assert digest('out/data')==src
        Path('out/data').unlink()
    Path('tiny').write_text('benchmark')
    for profile in ('standard','high','extreme'):
        print(profile,run([star,'create',profile+'.star','tiny','--password-stdin','--profile',profile],os.urandom(16).hex().encode()+b'\n'))
    os.chdir(Path(tmp).parent)


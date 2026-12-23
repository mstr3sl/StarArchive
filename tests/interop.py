"""Independent reader smoke test. Use only generated fixtures."""
from pathlib import Path
from argon2.low_level import hash_secret_raw, Type
from nacl.bindings import crypto_aead_xchacha20poly1305_ietf_decrypt as xopen
from cryptography.hazmat.primitives.ciphers.aead import AESGCM
import tempfile, sys, json, subprocess, os, blake3

def le(b):return int.from_bytes(b,'little')
def decode(path,secret):
    raw=path.read_bytes()
    h=raw[:100]
    assert h[:9]==b'STAR\r\n\x1a\xa7\x01'
    def frame(i,b,k,aad=h,clear=False):
        seq=i.to_bytes(8,'little')
        if h[9]==0:
            assert blake3.blake3(h+seq+b[:-32]).digest()==b[-32:]
            return b[:-32]
        nonce=h[36:52]+seq
        public=b[:-16] if clear else b''
        b=b[len(public):]
        aad+=public
        return public+(xopen(b,aad,nonce,k) if h[9]==1 else AESGCM(k).decrypt(nonce[-12:],b,aad))
    key=None
    if h[9]:
        wrap=hash_secret_raw(secret,h[20:36],le(h[16:20]),le(h[12:16])*1024,1,32,Type.ID)
        key=frame(0,h[52:],wrap,h[:52])
    n=le(raw[-8:])
    index=json.loads(frame(2**64-1,raw[-8-n:-8],key,clear=h[10]&1==0))
    pos=100
    out=bytearray()
    for i,(codec,sz,m) in enumerate(index['blocks'],1):
        assert codec==0
        block=frame(i,raw[pos:pos+m],key)
        assert len(block)==sz
        out+=block
        pos+=m
    assert pos+n+8==len(raw) and index['entries'][0]['size']==len(out)
    return out
star=Path(sys.argv[1]).resolve()
with tempfile.TemporaryDirectory() as tmp:
    root=Path(tmp)
    data=os.urandom(2100000)
    p=root/'input.bin'
    p.write_bytes(data)
    for i in range(3):
        a=root/f'fixture-{i}.star'
        args=[star,'create',a,p,'--level','store']
        secret=os.urandom(16).hex().encode()
        if i:args+=['--password-stdin']
        if i==2:args+=['--visible-names','--aes']
        subprocess.run(args,input=secret+b'\n',check=True)
        assert decode(a,secret)==data
print("Independent STAR v1 reader checks passed")


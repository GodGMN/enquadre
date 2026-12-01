from pathlib import Path
import os, shutil, subprocess as sp
root=Path.cwd(); out=root/'decoder-study';out.mkdir(exist_ok=True)
with (root/'Cargo.toml').open('a') as f:f.write('\n[[bin]]\nname = "codec-timing"\npath = "bench/decoder-study/decoder.rs"\n')
sp.run(['cargo','fetch','--locked'],check=True)
registry=next((Path.home()/'.cargo/registry/src').glob('*/image-0.25.10'))
local=Path(os.environ['RUNNER_TEMP'])/'image-study';shutil.copytree(registry,local)
config=f'patch.crates-io.image.path="{local.as_posix()}"'
for variant in ['base','shared']:
    if variant=='shared':
        patch=(root/'bench/decoder-study/shared-reader.patch').read_text(encoding='utf-8').encode()
        sp.run(['git','apply','--no-index','-'],cwd=local,input=patch,check=True)
    sp.run(['cargo','build','--profile','dist','--offline','--target','x86_64-pc-windows-msvc','--bins','--config',config],check=True)
    bin_dir=root/'target/x86_64-pc-windows-msvc/dist'
    shutil.copyfile(bin_dir/'Enquadre.exe',out/(variant+'.exe'))
    if variant=='base':sp.run([bin_dir/'codec-timing.exe','generate'],check=True)
    with (out/(variant+'-times.csv')).open('wb') as f:sp.run([bin_dir/'codec-timing.exe'],stdout=f,check=True)
    sp.run(['python','bench/codec-study/open.py',str(out/(variant+'.exe'))],check=True)
    shutil.copyfile('codec-results.json',out/(variant+'-formats.json'))

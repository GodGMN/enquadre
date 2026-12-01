"""Compare Windows release linkers and UCRT linkage without changing the shipped build."""
import json, os, shutil, subprocess as sp
from pathlib import Path

root = Path.cwd()
out = root / 'size-study'
out.mkdir(exist_ok=True)
vswhere = Path(os.environ['ProgramFiles(x86)']) / 'Microsoft Visual Studio/Installer/vswhere.exe'
vs = Path(sp.check_output([vswhere,'-latest','-products','*','-requires','Microsoft.VisualStudio.Component.VC.Tools.x86.x64','-property','installationPath'],text=True).strip())
vc = sorted((vs/'VC/Tools/MSVC').glob('*/bin/Hostx64/x64/dumpbin.exe'))[-1]
# Keep the C++ runtime static. Test the Windows system UCRT separately, including imports.
variants = {'msvc': [], 'icf': ['-C','link-arg=/OPT:ICF=10'],
    'llvm': ['-C','linker-flavor=msvc-lld'],
    'system-ucrt': ['-C','link-arg=/NODEFAULTLIB:libucrt.lib','-C','link-arg=ucrt.lib'],
}
results = {}
for name, flags in variants.items():
    proc=sp.run(['cargo','rustc','--locked','--profile','dist','--target','x86_64-pc-windows-msvc','--bin','Enquadre','--',*flags],stdout=sp.PIPE,stderr=sp.STDOUT)
    (out/(name+'-link.log')).write_bytes(proc.stdout)
    if proc.returncode:
        print(name, 'link failed',flush=True);results[name]={'returncode':proc.returncode};continue
    exe=out/(name+'.exe');shutil.copyfile('target/x86_64-pc-windows-msvc/dist/Enquadre.exe',exe)
    dep=sp.check_output([vc,'/dependents',exe],text=True,errors='replace')
    tests=sp.run(['python','bench/codec-study/open.py',exe],capture_output=True,timeout=140)
    (out/(name+'-codecs.log')).write_bytes(tests.stdout+tests.stderr)
    results[name]={'bytes':exe.stat().st_size,'imports':dep,'format_test_exit':tests.returncode}
    print(name,results[name],flush=True)
    (out/'link-sizes.json').write_text(json.dumps(results,indent=2))
(out/'link-sizes.json').write_text(json.dumps(results,indent=2))

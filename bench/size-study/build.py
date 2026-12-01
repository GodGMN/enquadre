"""Measure the whole two-process distribution, keeping the complete tray and GUI roles."""
from pathlib import Path
import shutil, subprocess, json

out = Path('size-study')
out.mkdir(exist_ok=True)
target = 'x86_64-pc-windows-msvc'
bin_dir = Path('target') / target / 'dist'

def cargo(arguments):
    subprocess.run(['cargo'] + arguments, check=True)

def single(label, options):
    cargo(['rustc', '--profile', 'dist', '--locked', '--target', target, '--bin', 'Enquadre'] + options)
    exe = out / (label+'.exe')
    shutil.copyfile(bin_dir/'Enquadre.exe', exe)
    return exe.stat().st_size

sizes = {}
sizes['intact'] = single('intact', [])
sizes['application_z'] = single('application-z',['--config', 'profile.dist.package.enquadre.opt-level="z"'])
source = Path('src/main.rs').read_text(encoding='utf-8')
start = source.index('    let launch = match std::env::args_os().nth(1) {')
end = source.index('\n}',start)
entry = source[start:end]
editor = entry.replace('None => win::Launch::Tray,', 'None => return,')
Path('src/editor-entry.rs').write_text(source[:start]+editor+source[end:],encoding='utf-8')
tray = '''    let mut args = std::env::args_os().skip(1).peekable();
    if args.peek().is_some() {
        let editor = std::env::current_exe().unwrap().with_file_name("EnquadreEditor.exe");
        let status = std::process::Command::new(editor).args(args).status().unwrap();
        std::process::exit(status.code().unwrap_or(1));
    }
    win::run(win::Launch::Tray);'''
Path('src/main.rs').write_text(source[:start]+tray+source[end:],encoding='utf-8')
p=Path('src/win/editor.rs');s=p.read_text(encoding='utf-8');old='let exe = std::env::current_exe().ok()?;';assert s.count(old)==1;p.write_text(s.replace(old,'let exe = std::env::current_exe().ok()?.with_file_name("EnquadreEditor.exe");'),encoding='utf-8')
with Path('Cargo.toml').open('a') as f:f.write('\n[[bin]]\nname = "EnquadreEditor"\npath = "src/editor-entry.rs"\n')
cargo(['build','--profile','dist','--locked','--target',target,'--bins'])
for name in ['Enquadre','EnquadreEditor']:
    exe = bin_dir/(name+'.exe');shutil.copyfile(exe,out/exe.name);sizes[name]=exe.stat().st_size
sizes['split_executables_total'] = sizes['Enquadre']+sizes['EnquadreEditor']
# Make the link roots explicit so the UI link cannot retain the resident tray entry.
p = Path('src/win/mod.rs')
s = p.read_text(encoding='utf-8')
a = s.index('pub fn run(launch: Launch) {')
b = s.index('    match launch {', a)
resident = s[a:b].replace('pub fn run(launch: Launch)', 'pub fn run_resident()') + '    run_tray();\n}\n\n'
s = s[:a] + resident + s[a:]
s = s.replace('Launch::Tray => run_tray(),', 'Launch::Tray => unreachable!(),')
p.write_text(s, encoding='utf-8')
p = Path('src/main.rs')
s = p.read_text(encoding='utf-8').replace('win::run(win::Launch::Tray);', 'win::run_resident();')
p.write_text(s, encoding='utf-8')
for name in ['Enquadre','EnquadreEditor']:
    cargo(['rustc','--profile','dist','--locked','--target',target,'--bin',name,'--','-C',f'link-arg=/MAP:{out/name}.map'])
    exe = bin_dir/(name+'.exe');shutil.copyfile(exe,out/('role-'+name+'.exe'));sizes['role_'+name]=exe.stat().st_size
sizes['split_role_total'] = sizes['role_Enquadre'] + sizes['role_EnquadreEditor']
(out/'sizes.json').write_text(json.dumps(sizes,indent=2));print(sizes)

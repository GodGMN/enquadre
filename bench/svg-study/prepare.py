"""Build-time capture text outlines and the corresponding text-free runtime SVG renderer."""
from pathlib import Path
import os, shutil, subprocess as sp
root=Path.cwd();out=root/'svg-study';out.mkdir(exist_ok=True)
sp.run(['cargo','fetch','--locked'],check=True)
registry=next((Path.home()/'.cargo/registry/src').glob('*/gpui-0.2.2'))
local=Path(os.environ['RUNNER_TEMP'])/'gpui-svg';shutil.copytree(registry,local)
config=f'patch.crates-io.gpui.path="{local.as_posix()}"'
def build(label):
    env={**os.environ,'CHROME_PNG':str(out/label)};(out/label).mkdir(exist_ok=True)
    sp.run(['cargo','test','--profile','dist','--offline','--config',config,'chrome::tests'],env=env,check=True)
    sp.run(['cargo','build','--profile','dist','--offline','--target','x86_64-pc-windows-msvc','--config',config],check=True)
    shutil.copyfile('target/x86_64-pc-windows-msvc/dist/Enquadre.exe',out/(label+'.exe'))
build('base')
p=Path('Cargo.toml');s=p.read_text();s=s.replace('resvg = { version = "0.45", default-features = false, features = ["text"] }','resvg = { version = "0.45", default-features = false }').replace('[build-dependencies]','''[build-dependencies]
ab_glyph = "0.2"
usvg = { version = "0.45", default-features = false, features = ["text"] }
roxmltree = "0.20"''');p.write_text(s)
p=Path('build.rs');s=p.read_text();p.write_text('#[path = "bench/svg-study/outline.rs"]\nmod outline;\n'+s.replace('    let base = "assets/fonts/Inter-Medium.ttf";','    outline::generate(&output);\n    let base = "assets/fonts/Inter-Medium.ttf";'))
p=local/'Cargo.toml';s=p.read_text();start=s.index('features = [',s.index('[dependencies.resvg]'));end=s.index('default-features = false',start);p.write_text(s[:start]+s[end:]);p=local/'src/svg_renderer.rs';s=p.read_text().replace('sync::{Arc, LazyLock}','sync::Arc');start=s.index('        static FONT_DB:');end=s.index('        Self {',start);p.write_text(s[:start]+'        let options = usvg::Options::default();\n'+s[end:]);
p=Path('src/chrome.rs');s=p.read_text();a=s.index('    pub fn label(');b=s.index('    /// The icon',a);s=s[:a]+'''    fn label_art(self) -> (&'static str, f32) {
        match self { Self::Copy => COPY, Self::Save => SAVE, Self::Edit => EDIT }
    }

'''+s[b:];a=s.index('const FONT:');b=s.index('/// A rasterized piece:',a);s=s[:a]+'''include!(concat!(env!("OUT_DIR"), "/capture-type.rs"));

'''+s[b:];s=s.replace('label_width(action.label(), FONT).ceil()','action.label_art().1.ceil()');a=s.index('static LABEL_FONT:');b=s.index('\n}',s.index('pub fn label_width(',a))+2;s=s[:a]+s[b:];s=s.replace('let (label, icon) = (action.label(), action.icon());','let (label, icon) = (action.label_art().0, action.icon());');s=s.replace('<text x="{}" y="{}" font-family="Inter" font-weight="500" font-size="{FONT}" fill="{TEXT}">{label}</text>','<path transform="translate({} {})" fill="{TEXT}" d="{label}"/>');a=s.index('    let body = format!(',s.index('pub fn badge('));b=s.index('    // No shadow',a);s=s[:a]+'''    let body = number_paths(text, 8., 16.5, size, SUBTLE, &BADGE_GLYPHS);
'''+s[b:];a=s.index('    let body = format!(',s.index('pub fn countdown('));b=s.index('    sprite(',a);s=s[:a]+'''    let text = seconds.to_string();
    let x = 20. - text.len() as f32 * 0.6 * 18. / 2.;
    let body = number_paths(&text, x, 27., 18., TEXT, &COUNTDOWN_GLYPHS);
'''+s[b:];a=s.index('/// JetBrains Mono advances');s=s[:a]+'''fn number_paths(text: &str, origin: f32, baseline: f32, size: f32, color: &str, glyphs: &[&str; 13]) -> String {
    use std::fmt::Write;
    let mut body = String::new();
    for (i,c) in text.chars().enumerate() {
        let ix = match c { '0'..='9' => c as usize - '0' as usize, '-' => 10, ',' => 11, '×' => 12, ' ' => continue, _ => unreachable!("numeric capture label") };
        let x = origin + i as f32 * (0.6 * size);
        write!(body, r#"<path transform="translate({x} {baseline})" fill="{color}" d="{}"/>"#, glyphs[ix]).unwrap();
    }
    body
}

'''+s[a:];a=s.index('    let options = usvg::Options {');b=s.index('    let tree =',a);s=s[:a]+'    let options = usvg::Options::default();\n'+s[b:];s=s.replace('Arc, LazyLock, Mutex','Arc, Mutex');p.write_text(s)
build('outlined')

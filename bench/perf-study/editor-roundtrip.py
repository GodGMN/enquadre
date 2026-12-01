"""Exercise the editor on a disposable runner using only a synthetic image and its own PNG export."""
from ctypes import POINTER, byref, c_size_t, c_void_p, create_unicode_buffer, string_at, windll, WINFUNCTYPE
from ctypes.wintypes import BOOL, DWORD, HWND, LPARAM, POINT, RECT, UINT
from io import BytesIO
from pathlib import Path
from PIL import Image, ImageChops
import json, os, subprocess, sys, tempfile, time

user, kernel = windll.user32, windll.kernel32
user.GetForegroundWindow.restype = HWND
user.GetClipboardOwner.restype = HWND
user.GetClipboardData.argtypes = [UINT]; user.GetClipboardData.restype = c_void_p
kernel.GlobalSize.argtypes = [c_void_p]; kernel.GlobalSize.restype = c_size_t
kernel.GlobalLock.argtypes = [c_void_p]; kernel.GlobalLock.restype = c_void_p
kernel.GlobalUnlock.argtypes = [c_void_p]
user.GetWindowThreadProcessId.argtypes = [HWND,POINTER(DWORD)]
user.WindowFromPoint.argtypes = [POINT]; user.WindowFromPoint.restype = HWND
user.SetWindowPos.argtypes = [HWND,HWND,UINT,UINT,UINT,UINT,UINT]
user.SetForegroundWindow.argtypes = [HWND]

def owner(window):
    p = DWORD(); user.GetWindowThreadProcessId(window,byref(p)); return p.value

def find_editor(pid):
    candidates=[]
    @WINFUNCTYPE(BOOL,HWND,LPARAM)
    def visit(hwnd,_):
        if owner(hwnd)==pid and user.IsWindowVisible(hwnd):
            c=create_unicode_buffer(80);user.GetClassNameW(hwnd,c,len(c))
            if c.value=='Zed::Window': candidates.append(hwnd)
        return True
    user.EnumWindows(visit,0);return next(iter(candidates),None)

def chord(hwnd,key):
    assert user.GetForegroundWindow()==hwnd, 'test editor does not own focus'
    user.keybd_event(0x11,0,0,0);user.keybd_event(ord(key),0,0,0)
    time.sleep(.04)
    user.keybd_event(ord(key),0,2,0);user.keybd_event(0x11,0,2,0)

def exported(hwnd,pid):
    old=user.GetClipboardSequenceNumber();chord(hwnd,'C')
    fmt=user.RegisterClipboardFormatW('PNG');limit=time.monotonic()+5
    while time.monotonic()<limit:
        time.sleep(.04)
        if old==user.GetClipboardSequenceNumber() or owner(user.GetClipboardOwner())!=pid:continue
        if not user.OpenClipboard(None): continue
        try:
            if owner(user.GetClipboardOwner())!=pid:continue
            handle=user.GetClipboardData(fmt)
            if not handle:continue
            ptr=kernel.GlobalLock(handle); assert ptr
            try: raw=string_at(ptr,kernel.GlobalSize(handle))
            finally: kernel.GlobalUnlock(handle)
        finally: user.CloseClipboard()
        with Image.open(BytesIO(raw)) as im:return im.convert('RGBA')
    raise RuntimeError('No fresh PNG from fixture editor')

def line(hwnd,pid):
    bounds=RECT();user.GetWindowRect(hwnd,byref(bounds));x=(bounds.left+bounds.right)//2;y=(bounds.top+bounds.bottom)//2
    for dx,dy in [(-45,-20),(50,20)]:assert owner(user.WindowFromPoint(POINT(x+dx,y+dy)))==pid
    user.SetCursorPos(x-45,y-20); time.sleep(.1);user.mouse_event(2,0,0,0,0)
    try:
        for step in range(1,11):user.SetCursorPos(x-45+step*9,y-20+step*4);time.sleep(.02)
    finally:user.mouse_event(4,0,0,0,0)
    time.sleep(.25)

def changed(a,b):
    assert a.size==b.size
    return sum(any(v) for v in ImageChops.difference(a,b).getdata())

def main():
    exe=Path(sys.argv[1]).resolve();summary={}
    with tempfile.TemporaryDirectory() as tmp:
        p=Path(tmp)/'Synthetic 日本語 Ж 🙂.png'; src=Image.new('RGBA',(480,320),(47,96,173,255));src.save(p)
        proc=subprocess.Popen([exe,p],env={**os.environ,'ENQUADRE_SETTINGS_DIR':tmp})
        try:
            end=time.monotonic()+15;hwnd=None
            while time.monotonic()<end and proc.poll() is None and not hwnd:
                hwnd=find_editor(proc.pid);time.sleep(.05)
            assert hwnd,'editor missing';user.SetForegroundWindow(hwnd);time.sleep(.5)
            base=exported(hwnd,proc.pid);summary['source_difference']=changed(src,base);assert summary['source_difference']==0
            line(hwnd,proc.pid);drawn=exported(hwnd,proc.pid);summary['annotated_pixels']=changed(base,drawn);assert summary['annotated_pixels']>0
            user.SetWindowPos(hwnd,None,15,20,840,640,0x0004);time.sleep(.3);chord(hwnd,'Z');time.sleep(.3)
            summary['after_resize_and_undo']=changed(base,exported(hwnd,proc.pid));assert summary['after_resize_and_undo']==0
            line(hwnd,proc.pid);summary['annotated_after_resize']=changed(base,exported(hwnd,proc.pid));assert summary['annotated_after_resize']>0
        finally:
            if proc.poll() is None:proc.terminate()
            proc.wait()
            Path('editor-roundtrip.json').write_text(json.dumps(summary,indent=2));print(summary)
if __name__ == '__main__':
    main()

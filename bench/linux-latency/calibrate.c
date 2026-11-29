// The timing floor for linux-latency: grabs Ctrl+Shift+F11 and, the moment it arrives, maps a
// black window over the whole screen (the moving square stops, so it reads as "frozen"). Escape
// unmaps it. Whatever linux-latency measures for this is the cost of the key path, the window
// manager and the compositor, with no capture work at all.
//   cc -O2 -o calibrate calibrate.c -lX11
#include <X11/Xlib.h>
#include <X11/keysym.h>
#include <stdio.h>
int main(int argc, char **argv) {
    Display *d = XOpenDisplay(NULL);
    Window root = DefaultRootWindow(d);
    int override = argc > 1;  // any argument: an override-redirect window instead of a managed one
    KeyCode f11 = XKeysymToKeycode(d, XK_F11), esc = XKeysymToKeycode(d, XK_Escape);
    unsigned mods[] = {0, Mod2Mask, LockMask, Mod2Mask | LockMask};
    for (int i = 0; i < 4; i++) XGrabKey(d, f11, ControlMask | ShiftMask | mods[i], root, True, GrabModeAsync, GrabModeAsync);
    XSetWindowAttributes a = {.background_pixel = 0, .override_redirect = override};
    Window w = XCreateWindow(d, root, 0, 0, DisplayWidth(d, 0), DisplayHeight(d, 0), 0, CopyFromParent, InputOutput, CopyFromParent, CWBackPixel | CWOverrideRedirect, &a);
    XSelectInput(d, w, KeyPressMask);
    for (;;) {
        XEvent e;
        XNextEvent(d, &e);
        if (e.type != KeyPress) continue;
        if (e.xkey.keycode == f11) {
            XMapRaised(d, w);
            XSetInputFocus(d, w, RevertToParent, CurrentTime);
            XGrabKeyboard(d, w, True, GrabModeAsync, GrabModeAsync, CurrentTime);
            XFlush(d);
        } else if (e.xkey.keycode == esc) {
            XUngrabKeyboard(d, CurrentTime);
            XUnmapWindow(d, w);
            XFlush(d);
        }
    }
}

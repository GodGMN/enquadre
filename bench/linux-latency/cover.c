// The desktop-shortcut floor: when started, covers the screen with a black override-redirect
// window at once, then exits on Escape. Bound to a desktop shortcut, linux-latency times the
// desktop's shortcut launch plus starting a tiny process, with no capture work at all.
//   cc -O2 -o cover cover.c -lX11
#include <X11/Xlib.h>
#include <X11/keysym.h>
int main(void) {
    Display *d = XOpenDisplay(NULL);
    Window root = DefaultRootWindow(d);
    XSetWindowAttributes a = {.background_pixel = 0, .override_redirect = True};
    Window w = XCreateWindow(d, root, 0, 0, DisplayWidth(d, 0), DisplayHeight(d, 0), 0, CopyFromParent, InputOutput, CopyFromParent, CWBackPixel | CWOverrideRedirect, &a);
    XSelectInput(d, w, KeyPressMask);
    XMapRaised(d, w);
    XFlush(d);
    // The keyboard goes to the cover once it is mapped, so Escape closes it.
    while (XGrabKeyboard(d, w, True, GrabModeAsync, GrabModeAsync, CurrentTime) != GrabSuccess) XSync(d, False);
    KeyCode esc = XKeysymToKeycode(d, XK_Escape);
    for (;;) {
        XEvent e;
        XNextEvent(d, &e);
        if (e.type == KeyPress && e.xkey.keycode == esc) return 0;
    }
}

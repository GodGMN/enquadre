// Display two independently sampled fixture timestamps at identical brightness.
#include <X11/Xlib.h>
#include <X11/Xutil.h>
#include <X11/keysym.h>
#include <unistd.h>
int main(void) {
    Display *d = XOpenDisplay(NULL);
    Window root = DefaultRootWindow(d);
    int w = DisplayWidth(d, 0), h = DisplayHeight(d, 0), x = w * .15, y = h * .4;
    XImage *early = XGetImage(d, root, x, y, 35, 1, AllPlanes, ZPixmap);
    usleep(100000);
    XImage *late = XGetImage(d, root, x, y, 35, 1, AllPlanes, ZPixmap);
    XPutPixel(late, 0, 0, XGetPixel(early, 0, 0));
    XSetWindowAttributes a = {.override_redirect=True,.background_pixel=0x808080};
    Window win = XCreateWindow(d,root,0,0,w,h,0,CopyFromParent,InputOutput,CopyFromParent,CWOverrideRedirect|CWBackPixel,&a);
    GC gc = XCreateGC(d,win,0,NULL);
    XMapRaised(d,win);
    XPutImage(d,win,gc,early,0,0,x,y,35,1);
    XSync(d,False);
    usleep(450000);
    XPutImage(d,win,gc,late,0,0,x,y,35,1);
    XSelectInput(d,win,KeyPressMask);
    XGrabKeyboard(d,win,True,GrabModeAsync,GrabModeAsync,CurrentTime);
    for (;;) {
        XEvent e;
        XNextEvent(d,&e);
        if (e.type == KeyPress && e.xkey.keycode == XKeysymToKeycode(d,XK_Escape)) break;
    }
    XCloseDisplay(d);
}

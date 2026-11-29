// linux-latency: the X11 counterpart of bench/mac-latency (macOS) and bench/latency (Windows).
//
// It times a screenshot tool's shortcut by when the tool's frozen capture screen shows, over the
// harness's own test pattern, so nothing of the owner's screen is ever read:
// - The harness covers the screen with a fullscreen window: a still gray area and a square that
//   changes brightness every 8 ms.
// - It presses the tool's shortcut with XTest and reads two small probe areas of the screen about
//   every millisecond (MIT-SHM).
// - `appear` is the first read where the still area changed (a capture screen drew over it).
// - `frozen` is the first read from which the square stopped changing for good: a frozen copy of
//   the screen covers it. A capture screen drawn over the live screen never freezes it.
// It also reads a tool's memory as the private memory of its processes (Private_Clean +
// Private_Dirty in /proc/PID/smaps_rollup), the counterpart of Task Manager's private working
// set and Activity Monitor's footprint.
//
//   linux-latency pattern --keys super+shift+s --procs Enquadre[,more] [--runs 21] [--gap 1500]
//                         [--window 2500] [--run "flameshot gui"] --out f
// With --run, the harness starts that command itself instead of pressing --keys: the tool's own
// time, without the desktop's shortcut launcher (Cinnamon's takes ~160 ms on its own).
//   linux-latency mem --procs flameshot[,more] [--samples 12] [--interval 5] --out f
//
// Build: cc -O2 -o linux-latency linux-latency.c -lX11 -lXext -lXtst -lpthread
// (needs a 24/32-bit TrueColor display, the usual case.)

#include <X11/Xatom.h>
#include <X11/Xlib.h>
#include <X11/Xutil.h>
#include <X11/extensions/XShm.h>
#include <X11/extensions/XTest.h>
#include <X11/keysym.h>
#include <ctype.h>
#include <dirent.h>
#include <pthread.h>
#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/ipc.h>
#include <sys/shm.h>
#include <sys/wait.h>
#include <time.h>
#include <signal.h>
#include <unistd.h>

static FILE *out;
static void emit(const char *fmt, ...) {
    va_list a;
    va_start(a, fmt);
    vfprintf(out, fmt, a);
    va_end(a);
    fputc('\n', out);
    fflush(out);
}
static void fail(const char *m) {
    fprintf(stderr, "linux-latency: %s\n", m);
    exit(1);
}
static const char *opt(int argc, char **argv, const char *name, const char *def) {
    for (int i = 1; i + 1 < argc; i++)
        if (argv[i][0] == '-' && argv[i][1] == '-' && !strcmp(argv[i] + 2, name)) return argv[i + 1];
    return def;
}
static double now_ms(void) {
    struct timespec t;
    clock_gettime(CLOCK_MONOTONIC, &t);
    return t.tv_sec * 1e3 + t.tv_nsec / 1e6;
}
static void sleep_ms(double ms) {
    struct timespec t = {(time_t)(ms / 1000), (long)((ms - (long)(ms / 1000) * 1000) * 1e6)};
    nanosleep(&t, NULL);
}

// ---- processes and memory ------------------------------------------------------------------

/// Whether process `pid`'s name (comm) is one of the comma-separated `names`.
static int is_tool(int pid, const char *names) {
    char path[64], comm[64] = {0};
    snprintf(path, sizeof path, "/proc/%d/comm", pid);
    FILE *f = fopen(path, "r");
    if (!f) return 0;
    if (!fgets(comm, sizeof comm, f)) comm[0] = 0;
    fclose(f);
    comm[strcspn(comm, "\n")] = 0;
    const char *p = names;
    size_t n = strlen(comm);
    while (*p) {
        const char *e = strchr(p, ',');
        size_t len = e ? (size_t)(e - p) : strlen(p);
        // comm is cut to 15 characters, so compare on what it keeps.
        size_t cmp = len > 15 ? 15 : len;
        if (n == cmp && !strncmp(comm, p, cmp)) return 1;
        if (!e) break;
        p = e + 1;
    }
    return 0;
}

/// Private memory (kB) of every process named in `names`, and how many there are.
static long tool_memory(const char *names, int *count) {
    DIR *d = opendir("/proc");
    struct dirent *e;
    long total = 0;
    *count = 0;
    while ((e = readdir(d))) {
        if (!isdigit((unsigned char)e->d_name[0])) continue;
        int pid = atoi(e->d_name);
        if (!is_tool(pid, names)) continue;
        char path[64], line[256];
        snprintf(path, sizeof path, "/proc/%d/smaps_rollup", pid);
        FILE *f = fopen(path, "r");
        if (!f) continue;
        (*count)++;
        while (fgets(line, sizeof line, f)) {
            long kb;
            if (sscanf(line, "Private_Clean: %ld", &kb) == 1 || sscanf(line, "Private_Dirty: %ld", &kb) == 1) total += kb;
        }
        fclose(f);
    }
    closedir(d);
    return total;
}

static int mem_cmd(int argc, char **argv) {
    const char *procs = opt(argc, argv, "procs", NULL);
    if (!procs) fail("--procs is required");
    int samples = atoi(opt(argc, argv, "samples", "12")), interval = atoi(opt(argc, argv, "interval", "5"));
    for (int i = 0; i < samples; i++) {
        int n;
        long kb = tool_memory(procs, &n);
        emit("{\"sample\":%d,\"processes\":%d,\"mb\":%.1f}", i, n, kb / 1024.0);
        if (i + 1 < samples) sleep(interval);
    }
    return 0;
}

// ---- keys ------------------------------------------------------------------------------------

/// Presses a chord like super+shift+s or ctrl+alt+shift+F5 as a keyboard would: modifiers down,
/// key down and up, modifiers up. Returns the time just before the key went down.
static double press(Display *d, const char *chord) {
    char buf[128];
    snprintf(buf, sizeof buf, "%s", chord);
    KeyCode codes[8];
    int n = 0;
    for (char *tok = strtok(buf, "+"); tok && n < 8; tok = strtok(NULL, "+")) {
        KeySym s;
        if (!strcasecmp(tok, "super")) s = XK_Super_L;
        else if (!strcasecmp(tok, "shift")) s = XK_Shift_L;
        else if (!strcasecmp(tok, "ctrl")) s = XK_Control_L;
        else if (!strcasecmp(tok, "alt")) s = XK_Alt_L;
        else if (!strcasecmp(tok, "esc")) s = XK_Escape;
        else if (!strcasecmp(tok, "print")) s = XK_Print;
        else if (!strcasecmp(tok, "return")) s = XK_Return;
        else s = XStringToKeysym(tok);
        if (s == NoSymbol) fail("unknown key in --keys");
        codes[n++] = XKeysymToKeycode(d, s);
    }
    for (int i = 0; i < n - 1; i++) XTestFakeKeyEvent(d, codes[i], True, CurrentTime);
    XSync(d, False);
    double t = now_ms();
    XTestFakeKeyEvent(d, codes[n - 1], True, CurrentTime);
    XTestFakeKeyEvent(d, codes[n - 1], False, CurrentTime);
    for (int i = n - 2; i >= 0; i--) XTestFakeKeyEvent(d, codes[i], False, CurrentTime);
    XFlush(d);
    return t;
}

// ---- the test pattern ------------------------------------------------------------------------

static int W, H;
static XRectangle moving_r, still_r;
static volatile int drawing = 1;
/// While set, the animation thread pauses (the self-test freezes the square itself).
static volatile int paused = 0;

/// Draws the moving square every 8 ms on its own connection, so it keeps changing while the
/// main thread polls.
static void *animate(void *win_ptr) {
    Window win = *(Window *)win_ptr;
    Display *d = XOpenDisplay(NULL);
    GC gc = XCreateGC(d, win, 0, NULL);
    for (int step = 0; drawing; step++) {
        if (paused) {
            sleep_ms(1);
            continue;
        }
        unsigned v = 0x30 + (step * 23) % 0xA0;
        XSetForeground(d, gc, (v << 16) | (v << 8) | v);
        XFillRectangle(d, win, gc, moving_r.x, moving_r.y, moving_r.width, moving_r.height);
        XFlush(d);
        sleep_ms(8);
    }
    XCloseDisplay(d);
    return NULL;
}

typedef struct {
    double t;
    double still, moving;
} Read;

/// Mean of the green channel over a probe image (32-bit pixels), every 4th pixel each way.
static double mean(XImage *img) {
    long sum = 0, n = 0;
    for (int y = 0; y < img->height; y += 4) {
        const unsigned int *row = (const unsigned int *)(img->data + y * img->bytes_per_line);
        for (int x = 0; x < img->width; x += 4) {
            sum += (row[x] >> 8) & 0xff;
            n++;
        }
    }
    return n ? (double)sum / n : 0;
}

static XImage *shm_image(Display *d, XShmSegmentInfo *info, int w, int h) {
    XImage *img = XShmCreateImage(d, DefaultVisual(d, DefaultScreen(d)), DefaultDepth(d, DefaultScreen(d)), ZPixmap, NULL, info, w, h);
    info->shmid = shmget(IPC_PRIVATE, img->bytes_per_line * img->height, IPC_CREAT | 0600);
    info->shmaddr = img->data = shmat(info->shmid, 0, 0);
    info->readOnly = False;
    XShmAttach(d, info);
    shmctl(info->shmid, IPC_RMID, 0);
    return img;
}

static int pattern_cmd(int argc, char **argv) {
    const char *keys = opt(argc, argv, "keys", NULL), *procs = opt(argc, argv, "procs", NULL);
    if (!keys || !procs) fail("--keys and --procs are required");
    int runs = atoi(opt(argc, argv, "runs", "21")), gap = atoi(opt(argc, argv, "gap", "1500"));
    // How long to watch after each press; a capture screen frozen before its last 300 ms counts.
    double window = atof(opt(argc, argv, "window", "2500"));
    XInitThreads();
    Display *d = XOpenDisplay(NULL);
    if (!d) fail("no X display");
    int screen = DefaultScreen(d);
    Window root = RootWindow(d, screen);
    W = DisplayWidth(d, screen);
    H = DisplayHeight(d, screen);
    moving_r = (XRectangle){(short)(W * 0.15), (short)(H * 0.4), (unsigned short)(W * 0.2), (unsigned short)(H * 0.2)};
    still_r = (XRectangle){(short)(W * 0.6), (short)(H * 0.4), (unsigned short)(W * 0.25), (unsigned short)(H * 0.2)};

    // A managed fullscreen window, so capture screens the tools open later stack above it.
    // --override: an override-redirect pattern window (no window-manager fullscreen handling).
    int override = !strcmp(opt(argc, argv, "override", "no"), "yes");
    XSetWindowAttributes a = {.background_pixel = 0x808080, .override_redirect = override};
    Window win = XCreateWindow(d, root, 0, 0, W, H, 0, CopyFromParent, InputOutput, CopyFromParent, CWBackPixel | CWOverrideRedirect, &a);
    XStoreName(d, win, "linux-latency pattern");
    Atom state = XInternAtom(d, "_NET_WM_STATE", False), fullscreen = XInternAtom(d, "_NET_WM_STATE_FULLSCREEN", False);
    XChangeProperty(d, win, state, XA_ATOM, 32, PropModeReplace, (unsigned char *)&fullscreen, 1);
    XMapRaised(d, win);
    XSync(d, False);
    sleep_ms(800);
    // The pointer rests low on the screen, away from the probes and any magnifier near them.
    XWarpPointer(d, None, root, 0, 0, 0, 0, W / 2, (int)(H * 0.85));
    XSync(d, False);
    pthread_t anim;
    pthread_create(&anim, NULL, animate, &win);

    XShmSegmentInfo si, mi;
    XImage *still_img = shm_image(d, &si, still_r.width, still_r.height);
    XImage *moving_img = shm_image(d, &mi, moving_r.width, moving_r.height);
    Read *reads = malloc(sizeof(Read) * 20000);
    sleep_ms(1000);

    for (int run = 0; run < runs; run++) {
        // The still area's value before the press.
        XShmGetImage(d, root, still_img, still_r.x, still_r.y, AllPlanes);
        double still0 = mean(still_img);
        // --selftest: no key; the harness itself paints the square black and stops it, which times
        // how long its own changes take to be seen (the method's floor).
        int selftest = !strcmp(keys, "selftest");
        double pressed;
        if (selftest) {
            paused = 1;
            sleep_ms(10);
            GC gc = XCreateGC(d, win, 0, NULL);
            XSetForeground(d, gc, 0);
            pressed = now_ms();
            XFillRectangle(d, win, gc, moving_r.x, moving_r.y, moving_r.width, moving_r.height);
            XFlush(d);
            XFreeGC(d, gc);
        } else if (opt(argc, argv, "run", NULL)) {
            // Detached, so the command's exit (or not) never blocks the reads.
            pressed = now_ms();
            if (fork() == 0) {
                setsid();
                if (fork() == 0) {
                    execl("/bin/sh", "sh", "-c", opt(argc, argv, "run", ""), (char *)NULL);
                    _exit(127);
                }
                _exit(0);
            }
            wait(NULL);
        } else {
            pressed = press(d, keys);
        }
        int n = 0;
        // Debug: --snap MS saves the whole screen at that time in run 0 as snap.ppm. Only the
        // test pattern and the tool's capture screen are on screen while it runs.
        double snap_at = atof(opt(argc, argv, "snap", "-1"));
        int snapped = 0;
        while (now_ms() - pressed < window && n < 20000) {
            XShmGetImage(d, root, still_img, still_r.x, still_r.y, AllPlanes);
            XShmGetImage(d, root, moving_img, moving_r.x, moving_r.y, AllPlanes);
            reads[n++] = (Read){now_ms() - pressed, mean(still_img), mean(moving_img)};
            if (run == 0 && snap_at >= 0 && !snapped && now_ms() - pressed >= snap_at) {
                snapped = 1;
                XImage *full = XGetImage(d, root, 0, 0, W, H, AllPlanes, ZPixmap);
                FILE *f = fopen("snap.ppm", "wb");
                fprintf(f, "P6 %d %d 255\n", W / 4, H / 4);
                for (int y = 0; y < H; y += 4)
                    for (int x = 0; x < W; x += 4) {
                        unsigned long px = XGetPixel(full, x, y);
                        unsigned char rgb[3] = {(px >> 16) & 0xff, (px >> 8) & 0xff, px & 0xff};
                        fwrite(rgb, 1, 3, f);
                    }
                fclose(f);
                XDestroyImage(full);
            }
            sleep_ms(0.5);
        }
        if (getenv("LL_TRACE"))
            for (int i = 0; i < n; i += 4) fprintf(stderr, "  run %d  %.1f ms  still %.1f  moving %.1f\n", run, reads[i].t, reads[i].still, reads[i].moving);
        double appear = -1, frozen = -1;
        for (int i = 0; i < n; i++)
            if (reads[i].t > 15 && (reads[i].still - still0 > 3 || still0 - reads[i].still > 3)) {
                appear = reads[i].t;
                break;
            }
        // The last read whose square differs from the one before: from there on it no longer
        // changes. A live square changes every 8 ms, so a final value reached well before the
        // end means a frozen copy covers it.
        for (int i = n - 1; i > 0; i--)
            if (reads[i].t > 15 && (reads[i].moving - reads[i - 1].moving > 1 || reads[i - 1].moving - reads[i].moving > 1)) {
                if (reads[i].t < window - 300) frozen = reads[i].t;
                break;
            }
        // Close the capture screen; press Escape again until the square moves once more.
        const char *closed = "escape";
        if (selftest) {
            paused = 0;
            emit("{\"run\":%d,\"selftest_frozen\":%.1f,\"reads\":%d}", run, frozen, n);
            sleep_ms(gap);
            continue;
        }
        press(d, "esc");
        for (int attempt = 0; attempt < 30; attempt++) {
            sleep_ms(100);
            XShmGetImage(d, root, moving_img, moving_r.x, moving_r.y, AllPlanes);
            double m1 = mean(moving_img);
            sleep_ms(20);
            XShmGetImage(d, root, moving_img, moving_r.x, moving_r.y, AllPlanes);
            if (mean(moving_img) != m1) break;
            if (attempt == 5 || attempt == 15) {
                press(d, "esc");
                closed = "escape-again";
            }
            if (attempt == 29) closed = "still-open";
        }
        char a_s[32] = "null", f_s[32] = "null";
        if (appear >= 0) snprintf(a_s, sizeof a_s, "%.1f", appear);
        if (frozen >= 0) snprintf(f_s, sizeof f_s, "%.1f", frozen);
        emit("{\"run\":%d,\"appear\":%s,\"frozen\":%s,\"reads\":%d,\"closed\":\"%s\"}", run, a_s, f_s, n, closed);
        // The pattern window goes back on top in case a tool left another window over it.
        XRaiseWindow(d, win);
        XSync(d, False);
        sleep_ms(gap);
    }
    drawing = 0;
    pthread_join(anim, NULL);
    XDestroyWindow(d, win);
    XCloseDisplay(d);
    (void)procs;
    return 0;
}

int main(int argc, char **argv) {
    if (argc < 2) fail("usage: pattern ... | mem ...");
    const char *path = opt(argc, argv, "out", NULL);
    out = path ? fopen(path, "w") : stdout;
    if (!out) fail("cannot open --out");
    if (!strcmp(argv[1], "pattern")) return pattern_cmd(argc, argv);
    if (!strcmp(argv[1], "mem")) return mem_cmd(argc, argv);
    fail("usage: pattern ... | mem ...");
}

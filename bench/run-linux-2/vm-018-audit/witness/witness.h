// Independent reader. A second X client polls one scanline of the auxiliary
// clock with XGetImage. Preserve the two references and all 12 raw bit values.
#include <stdatomic.h>
static atomic_int observing;
static void *observe_strip(void *arg) {
    Display *display = XOpenDisplay(NULL);
    char path[64];
    snprintf(path, sizeof path, "strip-%d.csv", *(int *)arg);
    FILE *stream = fopen(path, "w");
    while (atomic_load(&observing)) {
        double before = now_ms();
        XImage *line = XGetImage(display, DefaultRootWindow(display),
                                 (int)(W * .24), H / 2 + 4, 112, 1, AllPlanes, ZPixmap);
        double after = now_ms();
        fprintf(stream, "%.3f,%.3f", before, after);
        for (int bit = 0; bit < 14; bit++)
            fprintf(stream, ",%lu", (XGetPixel(line, bit * 8 + 4, 0) >> 8) & 255);
        fputc('\n', stream);
        XDestroyImage(line);
        sleep_ms(2);
    }
    fclose(stream);
    XCloseDisplay(display);
    return NULL;
}

// A fully transparent overlay-layer surface over the whole nested output.
//
// Task 099 (D-90, D-91): the nested compositor delivers the host's pointer to
// whatever surface is under it, so a frame depended on where the owner's mouse
// happened to rest. This surface is topmost and covers every pixel, so it takes
// pointer focus and the application never gets an enter or a motion. It asks
// for no keyboard focus, so the application keeps it (wtype still types into
// it). It draws nothing (an all-zero ARGB buffer), and a window screenshot
// captures the window, not layers.
//
// It is also an instrument: it logs the pointer events it receives, which says
// whether the host's pointer was over the window at all. A frame that matches
// its baseline proves nothing about the pointer unless this log shows an enter.
//
// usage: pointer-shield <log-file>   (WAYLAND_DISPLAY selects the compositor)
#define _GNU_SOURCE
#include <errno.h>
#include <poll.h>
#include <stdarg.h>
#include <signal.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>
#include <unistd.h>
#include <wayland-client.h>
#include "wlr-layer-shell-client-protocol.h"

static struct wl_compositor *compositor;
static struct wl_shm *shm;
static struct zwlr_layer_shell_v1 *shell;
static struct wl_surface *surface;
static struct zwlr_layer_surface_v1 *layer;
static FILE *outf;
static volatile sig_atomic_t running = 1;
static unsigned long enters, leaves, motions, buttons, axes;
static int mapped;

static void say(const char *fmt, ...) __attribute__((format(printf, 1, 2)));
static void say(const char *fmt, ...) {
    va_list ap;
    va_start(ap, fmt);
    vfprintf(outf, fmt, ap);
    va_end(ap);
    fputc('\n', outf);
    fflush(outf);
}

static void on_signal(int sig) { (void)sig; running = 0; }

static void pt_enter(void *d, struct wl_pointer *p, uint32_t s, struct wl_surface *sf, wl_fixed_t x, wl_fixed_t y) {
    (void)d; (void)p; (void)s; (void)sf;
    enters++;
    say("pointer-enter %.0f %.0f", wl_fixed_to_double(x), wl_fixed_to_double(y));
}
static void pt_leave(void *d, struct wl_pointer *p, uint32_t s, struct wl_surface *sf) {
    (void)d; (void)p; (void)s; (void)sf;
    leaves++;
    say("pointer-leave");
}
static void pt_motion(void *d, struct wl_pointer *p, uint32_t t, wl_fixed_t x, wl_fixed_t y) {
    (void)d; (void)p; (void)t; (void)x; (void)y;
    motions++;
}
static void pt_button(void *d, struct wl_pointer *p, uint32_t s, uint32_t t, uint32_t b, uint32_t st) {
    (void)d; (void)p; (void)s; (void)t; (void)b; (void)st;
    buttons++;
}
static void pt_axis(void *d, struct wl_pointer *p, uint32_t t, uint32_t a, wl_fixed_t v) {
    (void)d; (void)p; (void)t; (void)a; (void)v;
    axes++;
}
static void pt_frame(void *d, struct wl_pointer *p) { (void)d; (void)p; }
static void pt_axis_source(void *d, struct wl_pointer *p, uint32_t s) { (void)d; (void)p; (void)s; }
static void pt_axis_stop(void *d, struct wl_pointer *p, uint32_t t, uint32_t a) { (void)d; (void)p; (void)t; (void)a; }
static void pt_axis_discrete(void *d, struct wl_pointer *p, uint32_t a, int32_t v) { (void)d; (void)p; (void)a; (void)v; }
static const struct wl_pointer_listener pointer_listener = {
    .enter = pt_enter, .leave = pt_leave, .motion = pt_motion, .button = pt_button,
    .axis = pt_axis, .frame = pt_frame, .axis_source = pt_axis_source,
    .axis_stop = pt_axis_stop, .axis_discrete = pt_axis_discrete,
};

static void seat_caps(void *d, struct wl_seat *seat, uint32_t caps) {
    (void)d;
    if (caps & WL_SEAT_CAPABILITY_POINTER)
        wl_pointer_add_listener(wl_seat_get_pointer(seat), &pointer_listener, NULL);
}
static void seat_name(void *d, struct wl_seat *s, const char *n) { (void)d; (void)s; (void)n; }
static const struct wl_seat_listener seat_listener = { seat_caps, seat_name };

static void reg_global(void *d, struct wl_registry *r, uint32_t name, const char *iface, uint32_t ver) {
    (void)d;
    if (!strcmp(iface, wl_compositor_interface.name))
        compositor = wl_registry_bind(r, name, &wl_compositor_interface, 4);
    else if (!strcmp(iface, wl_shm_interface.name))
        shm = wl_registry_bind(r, name, &wl_shm_interface, 1);
    else if (!strcmp(iface, zwlr_layer_shell_v1_interface.name))
        shell = wl_registry_bind(r, name, &zwlr_layer_shell_v1_interface, ver < 4 ? ver : 4);
    else if (!strcmp(iface, wl_seat_interface.name)) {
        struct wl_seat *s = wl_registry_bind(r, name, &wl_seat_interface, ver < 5 ? ver : 5);
        wl_seat_add_listener(s, &seat_listener, NULL);
    }
}
static void reg_remove(void *d, struct wl_registry *r, uint32_t n) { (void)d; (void)r; (void)n; }
static const struct wl_registry_listener reg_listener = { reg_global, reg_remove };

static void ls_configure(void *d, struct zwlr_layer_surface_v1 *ls, uint32_t serial, uint32_t w, uint32_t h) {
    (void)d;
    zwlr_layer_surface_v1_ack_configure(ls, serial);
    if (w == 0 || h == 0) return;
    int stride = (int)w * 4;
    size_t size = (size_t)stride * h;
    int fd = memfd_create("pointer-shield", MFD_CLOEXEC);
    if (fd < 0 || ftruncate(fd, (off_t)size) < 0) { say("error: no shm buffer (%s)", strerror(errno)); running = 0; return; }
    // Fresh memfd pages are zero: ARGB 0,0,0,0 is fully transparent.
    struct wl_shm_pool *pool = wl_shm_create_pool(shm, fd, (int)size);
    struct wl_buffer *buf = wl_shm_pool_create_buffer(pool, 0, (int)w, (int)h, stride, WL_SHM_FORMAT_ARGB8888);
    wl_shm_pool_destroy(pool);
    close(fd);
    wl_surface_attach(surface, buf, 0, 0);
    wl_surface_damage_buffer(surface, 0, 0, (int)w, (int)h);
    wl_surface_commit(surface);
    if (!mapped) { mapped = 1; say("READY %ux%u", w, h); }
}
static void ls_closed(void *d, struct zwlr_layer_surface_v1 *ls) { (void)d; (void)ls; say("closed by the compositor"); running = 0; }
static const struct zwlr_layer_surface_v1_listener layer_listener = { ls_configure, ls_closed };

int main(int argc, char **argv) {
    if (argc != 2) { fprintf(stderr, "usage: %s <log-file>\n", argv[0]); return 2; }
    outf = fopen(argv[1], "w");
    if (!outf) { perror("log"); return 2; }
    // sigaction without SA_RESTART: signal() restarts the blocking read in
    // wl_display_dispatch, so a TERM would never end the loop.
    struct sigaction sa;
    memset(&sa, 0, sizeof sa);
    sa.sa_handler = on_signal;
    sigaction(SIGTERM, &sa, NULL);
    sigaction(SIGINT, &sa, NULL);
    struct wl_display *dpy = wl_display_connect(NULL);
    if (!dpy) { say("error: cannot connect to the compositor"); return 1; }
    struct wl_registry *reg = wl_display_get_registry(dpy);
    wl_registry_add_listener(reg, &reg_listener, NULL);
    wl_display_roundtrip(dpy);
    if (!compositor || !shm || !shell) { say("error: compositor lacks wl_compositor, wl_shm or wlr-layer-shell"); return 1; }
    surface = wl_compositor_create_surface(compositor);
    layer = zwlr_layer_shell_v1_get_layer_surface(shell, surface, NULL, ZWLR_LAYER_SHELL_V1_LAYER_OVERLAY, "mk-pointer-shield");
    zwlr_layer_surface_v1_add_listener(layer, &layer_listener, NULL);
    zwlr_layer_surface_v1_set_anchor(layer, ZWLR_LAYER_SURFACE_V1_ANCHOR_TOP | ZWLR_LAYER_SURFACE_V1_ANCHOR_BOTTOM |
                                                ZWLR_LAYER_SURFACE_V1_ANCHOR_LEFT | ZWLR_LAYER_SURFACE_V1_ANCHOR_RIGHT);
    zwlr_layer_surface_v1_set_size(layer, 0, 0);
    zwlr_layer_surface_v1_set_exclusive_zone(layer, -1);
    zwlr_layer_surface_v1_set_keyboard_interactivity(layer, ZWLR_LAYER_SURFACE_V1_KEYBOARD_INTERACTIVITY_NONE);
    wl_surface_commit(surface);
    // An explicit poll with a timeout, not wl_display_dispatch: libwayland
    // retries its own poll on EINTR, so a signal alone would never end a
    // blocking dispatch.
    while (running) {
        while (wl_display_prepare_read(dpy) != 0)
            if (wl_display_dispatch_pending(dpy) == -1) goto done;
        if (wl_display_flush(dpy) == -1 && errno != EAGAIN) { wl_display_cancel_read(dpy); break; }
        struct pollfd pfd = { .fd = wl_display_get_fd(dpy), .events = POLLIN };
        int r = poll(&pfd, 1, 250);
        if (r > 0) { if (wl_display_read_events(dpy) == -1) break; }
        else wl_display_cancel_read(dpy);
        if (wl_display_dispatch_pending(dpy) == -1) break;
    }
done:
    say("summary enters=%lu leaves=%lu motions=%lu buttons=%lu axes=%lu", enters, leaves, motions, buttons, axes);
    return 0;
}

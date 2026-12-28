// Gibt sich gegenüber dem Spiel als Controller aus, mit denselben Knöpfen und Achsen, die der Kernel meldet
// (drivers/hid/hid-nintendo.c, 6.17). So lassen sich Joy-Cons prüfen, ohne dass welche da sind.
// Die Geräte heißen /dev/input/event100 und so weiter, ihre Ereignisse kommen aus FIFOs im Ordner $ATTRAPPE.
// Gebaut und gestartet wird das von pruefe.py.
#define _GNU_SOURCE
#include <dlfcn.h>
#include <errno.h>
#include <fcntl.h>
#include <linux/input.h>
#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>
#include <sys/ioctl.h>
struct dev { const char *name; unsigned short id[4]; int tasten[24]; int achsen[8]; };
static struct dev devs[] = {
 {"Pro Controller",{5,0x57e,0x2009,0x8001},{BTN_EAST,BTN_SOUTH,BTN_NORTH,BTN_WEST,BTN_TL,BTN_TR,BTN_TL2,BTN_TR2,BTN_SELECT,BTN_START,BTN_THUMBL,BTN_THUMBR,BTN_MODE,BTN_Z,-1},{ABS_X,ABS_Y,ABS_RX,ABS_RY,ABS_HAT0X,ABS_HAT0Y,-1}},
 {"Joy-Con (L)",{5,0x57e,0x2006,0x8001},{BTN_TL,BTN_TL2,BTN_SELECT,BTN_THUMBL,BTN_DPAD_UP,BTN_DPAD_DOWN,BTN_DPAD_LEFT,BTN_DPAD_RIGHT,BTN_Z,BTN_TR,BTN_TR2,-1},{ABS_X,ABS_Y,-1}},
 {"Joy-Con (R)",{5,0x57e,0x2007,0x8001},{BTN_EAST,BTN_SOUTH,BTN_NORTH,BTN_WEST,BTN_TR,BTN_TR2,BTN_START,BTN_THUMBR,BTN_MODE,BTN_TL,BTN_TL2,-1},{ABS_RX,ABS_RY,-1}},
 {"Nintendo Switch Combined Joy-Cons",{6,0x57e,0x2008,0},{BTN_Z,BTN_SOUTH,BTN_EAST,BTN_NORTH,BTN_WEST,BTN_TL,BTN_TR,BTN_TL2,BTN_TR2,BTN_SELECT,BTN_START,BTN_MODE,BTN_THUMBL,BTN_THUMBR,BTN_DPAD_UP,BTN_DPAD_DOWN,BTN_DPAD_LEFT,BTN_DPAD_RIGHT,-1},{ABS_X,ABS_Y,ABS_RX,ABS_RY,-1}},
 {"Microsoft X-Box 360 pad",{3,0x45e,0x28e,0x110},{BTN_SOUTH,BTN_EAST,BTN_NORTH,BTN_WEST,BTN_TL,BTN_TR,BTN_SELECT,BTN_START,BTN_MODE,BTN_THUMBL,BTN_THUMBR,-1},{ABS_X,ABS_Y,ABS_Z,ABS_RX,ABS_RY,ABS_RZ,ABS_HAT0X,-1}},
};
static struct dev *von_fd[4096]; static char rat_fd[4096];
#define REAL(n) ((typeof(&n))dlsym(RTLD_NEXT, #n))
static int oeffnen(const char *p, int fl) {
  int nr = atoi(p + strlen("/dev/input/event")) - 100;
  if (nr < 0 || nr >= (int)(sizeof devs / sizeof *devs)) { errno = ENOENT; return -1; }
  char w[300]; snprintf(w, 300, "%s/event%d", getenv("ATTRAPPE"), nr + 100);
  int fd = REAL(open)(w, O_RDWR | O_NONBLOCK | (fl & O_CLOEXEC));
  if (fd >= 0) { von_fd[fd] = &devs[nr]; rat_fd[fd] = 0; } // Beim ersten Öffnen rät SDL nur, ob es ein Controller ist. Sonst sagt das udev.
  return fd;
}
int open(const char *p, int fl, ...) { va_list a; va_start(a, fl); int m = va_arg(a, int); va_end(a);
  if (!strncmp(p, "/dev/input/event", 16)) return oeffnen(p, fl); return REAL(open)(p, fl, m); }
int open64(const char *p, int fl, ...) { va_list a; va_start(a, fl); int m = va_arg(a, int); va_end(a);
  if (!strncmp(p, "/dev/input/event", 16)) return oeffnen(p, fl); return REAL(open64)(p, fl, m); }
int close(int fd) { if (fd >= 0 && fd < 4096) von_fd[fd] = 0; return REAL(close)(fd); }
void *dlopen(const char *n, int f) { if (n && strstr(n, "libudev")) return 0; return REAL(dlopen)(n, f); }
static void bit(unsigned char *b, int n, int gr) { if (n / 8 < gr) b[n / 8] |= 1 << (n % 8); }
int ioctl(int fd, unsigned long r, ...) { va_list a; va_start(a, r); void *p = va_arg(a, void *); va_end(a);
  struct dev *d = fd >= 0 && fd < 4096 ? von_fd[fd] : 0;
  if (!d) return REAL(ioctl)(fd, r, p);
  int nr = _IOC_NR(r), gr = _IOC_SIZE(r); unsigned char *b = p;
  if (_IOC_TYPE(r) != 'E' || _IOC_DIR(r) != _IOC_READ) { errno = EINVAL; return -1; }
  if (nr == 0x01) { *(int *)p = 0x010001; return 0; }
  if (nr == 0x02) { memcpy(p, d->id, 8); return 0; }
  if (nr == 0x06) { snprintf(p, gr, "%s", d->name); return strlen(d->name) + 1; }
  if (nr == 0x08) { snprintf(p, gr, "98:b6:00:00:00:%02x", (int)(d - devs)); return 18; }
  if (nr >= 0x40 && nr < 0x80) { struct input_absinfo *i = p; memset(i, 0, sizeof *i); int hut = nr - 0x40 >= ABS_HAT0X;
    i->minimum = hut ? -1 : -32767; i->maximum = hut ? 1 : 32767; i->fuzz = hut ? 0 : 250; i->flat = hut ? 0 : 500; return 0; }
  if (nr >= 0x20 && nr < 0x40) { memset(p, 0, gr); int ev = nr - 0x20;
    if (ev == 0) { rat_fd[fd] = 1; bit(b, EV_SYN, gr); bit(b, EV_KEY, gr); bit(b, EV_ABS, gr); }
    if (ev == EV_KEY) for (int i = 0; d->tasten[i] >= 0; i++) bit(b, d->tasten[i], gr);
    if (ev == EV_ABS) for (int i = 0; d->achsen[i] >= 0; i++) bit(b, d->achsen[i], gr);
    if (rat_fd[fd] && ev == EV_KEY) bit(b, BTN_SOUTH, gr);
    if (rat_fd[fd] && ev == EV_ABS) { bit(b, ABS_X, gr); bit(b, ABS_Y, gr); }
    return gr; }
  memset(p, 0, gr); return gr; }
#include <sys/stat.h>
int fstat(int fd, struct stat *s) { int r = REAL(fstat)(fd, s); if (!r && fd >= 0 && fd < 4096 && von_fd[fd]) s->st_rdev = 3400 + (von_fd[fd] - devs); return r; }
int fstat64(int fd, struct stat64 *s) { int r = REAL(fstat64)(fd, s); if (!r && fd >= 0 && fd < 4096 && von_fd[fd]) s->st_rdev = 3400 + (von_fd[fd] - devs); return r; }
int __fxstat(int v, int fd, struct stat *s) { return fstat(fd, s); }
int __fxstat64(int v, int fd, struct stat64 *s) { return fstat64(fd, s); }

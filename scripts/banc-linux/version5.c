/* Banc seulement : Hyprland demande xdg_wm_base v6, sway n'annonce que la v5. */
#define _GNU_SOURCE
#include <dlfcn.h>
#include <stdarg.h>
#include <string.h>
#include <wayland-client-core.h>
struct wl_proxy *wl_proxy_marshal_flags(struct wl_proxy *p, uint32_t op, const struct wl_interface *i, uint32_t v, uint32_t f, ...) {
  extern const char *wl_proxy_get_class(struct wl_proxy *);
  const struct wl_interface *pi = wl_proxy_get_interface(p);
  const char *s = pi->methods[op].signature;
  union wl_argument a[20]; int n = 0; va_list l; va_start(l, f);
  for (; *s; s++) switch (*s) {
    case 'i': a[n++].i = va_arg(l, int32_t); break;
    case 'u': a[n++].u = va_arg(l, uint32_t); break;
    case 'f': a[n++].f = va_arg(l, wl_fixed_t); break;
    case 's': a[n++].s = va_arg(l, const char *); break;
    case 'o': a[n++].o = va_arg(l, struct wl_object *); break;
    case 'n': a[n++].o = va_arg(l, struct wl_object *); break;
    case 'a': a[n++].a = va_arg(l, struct wl_array *); break;
    case 'h': a[n++].h = va_arg(l, int32_t); break; }
  va_end(l);
  if (i && !strcmp(i->name, "xdg_wm_base") && !strcmp(pi->name, "wl_registry") && v > 5) { v = 5; a[2].u = 5; }
  return wl_proxy_marshal_array_flags(p, op, i, v, f, a);
}

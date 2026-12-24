// The one place in the interface that knows which operating system it runs on. Components ask
// here, or read a catalog that has already been adapted (`i18n/mac.ts`, `i18n/linux.ts`), rather than testing
// the system themselves.

/** Whether the interface runs on a Mac, from the webview's user agent (WebKit on macOS). Read
 *  once: the system does not change under a running window. */
export const isMac: boolean =
	typeof navigator !== 'undefined' && /Macintosh|Mac OS X/.test(navigator.userAgent);

/** Whether the interface runs on Linux, from the webview's user agent (WebKitGTK says X11 and
 *  Linux, under Wayland too). Android is not a target, but its user agent says Linux as well. */
export const isLinux: boolean =
	typeof navigator !== 'undefined' &&
	/Linux/.test(navigator.userAgent) &&
	!/Android/.test(navigator.userAgent);

/** Whether the system's own settings can be opened at a given page (`links.rs`). Every Linux
 *  desktop has a settings app of its own, so there is none to open there. */
export const hasSettingsPages = !isLinux;

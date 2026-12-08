/** Shows a short message at the bottom of the screen. */
export function toast(message: string): void {
    window.dispatchEvent(new CustomEvent('hexcode:toast', { detail: message }));
}

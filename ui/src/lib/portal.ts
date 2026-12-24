/** Moves an element to the end of the document. Glass panes blur what is behind them, and a blurred
 *  pane becomes the frame that `position: fixed` measures from; a popover has to leave it to be
 *  placed in the window. */
export function portal(node: HTMLElement) {
  document.body.append(node);
  return { destroy: () => node.remove() };
}
/** Where a floating panel goes: below its control from the reading start, or above when the window
 *  has no room below, and always inside the window. */
export function place(anchor: DOMRect, width: number, height: number, rtl: boolean) {
  const start = rtl ? anchor.right - width : anchor.left;
  const left = Math.max(8, Math.min(innerWidth - width - 8, start));
  const below = anchor.bottom + 6 + height <= innerHeight - 8 || anchor.top < height + 14;
  const top = below ? Math.min(anchor.bottom + 6, innerHeight - height - 8) : anchor.top - 6 - height;
  return { left, top: Math.max(8, top), below };
}

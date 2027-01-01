// <app> - `useChartSize`: measures a container with ResizeObserver and returns
// its current width/height so a chart can lay out its SVG fluidly.
//
// The ref must be attached to a block element. The hook is a no-op on the server
// (SSR / renderToString): the effect never runs, so the first paint uses the
// fallback width rather than zero.

import { useEffect, useRef, useState, type RefObject } from "react";

export interface ChartSize {
  /** Measured content width in CSS pixels. */
  readonly width: number;
  /** Measured content height in CSS pixels (0 until the container is sized). */
  readonly height: number;
}

const FALLBACK_WIDTH = 640;

export function useChartSize<T extends HTMLElement>(
  fallbackWidth: number = FALLBACK_WIDTH,
): readonly [RefObject<T | null>, ChartSize] {
  const ref = useRef<T | null>(null);
  const [size, setSize] = useState<ChartSize>({ width: fallbackWidth, height: 0 });

  useEffect(() => {
    const node = ref.current;
    if (!node) return;

    // Seed from the live box immediately so we do not render at the fallback for
    // a frame when the container is already laid out.
    const rect = node.getBoundingClientRect();
    if (rect.width > 0) {
      setSize({ width: rect.width, height: rect.height });
    }

    const observer = new ResizeObserver((entries) => {
      const entry = entries[0];
      if (!entry) return;
      const { width, height } = entry.contentRect;
      // Avoid a state update (and re-render) when nothing meaningfully changed.
      setSize((prev) =>
        Math.round(prev.width) === Math.round(width) && Math.round(prev.height) === Math.round(height)
          ? prev
          : { width, height },
      );
    });

    observer.observe(node);
    return () => {
      observer.disconnect();
    };
  }, []);

  return [ref, size];
}

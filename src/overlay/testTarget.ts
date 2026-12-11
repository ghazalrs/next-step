/** A rectangle in logical pixels, from the top-left of the main screen. */
export type Frame = {
  x: number;
  y: number;
  width: number;
  height: number;
};

/** Stands in for a real target until phase 9 maps one. Placed clear of the strip. */
export const TEST_TARGET: Frame = { x: 160, y: 200, width: 240, height: 44 };

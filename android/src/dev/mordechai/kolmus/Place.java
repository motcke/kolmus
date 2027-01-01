package dev.mordechai.kolmus;

/** Where a row that is dragged goes, in a column of rows: each with its top and its height, which may differ. */
final class Place {
    private Place() {}

    /** The place of row `from` after it was dragged `by`: it passes a row when its edge passes that row's middle. */
    static int of(int[] top, int[] height, int from, float by) {
        int to = from;
        float first = top[from] + by, last = first + height[from];
        while (to + 1 < top.length && last > top[to + 1] + height[to + 1] / 2f) to++;
        if (to == from) while (to > 0 && first < top[to - 1] + height[to - 1] / 2f) to--;
        return to;
    }

    /** How far row i moves from where it was, when row `from` is at the place `to`. */
    static int shift(int[] top, int[] height, int from, int to, int i) {
        if (i == from) return to > from ? top[to] + height[to] - height[from] - top[from] : top[to] - top[from];
        // the room that the dragged row leaves, with the space between two rows
        int room = from + 1 < top.length ? top[from + 1] - top[from] : top[from] + height[from] - top[from - 1] - height[from - 1];
        return i > from && i <= to ? -room : i < from && i >= to ? room : 0;
    }

    /** Within the column: not above the first row, and not below the last. */
    static float within(int[] top, int[] height, int from, float by) {
        int n = top.length - 1;
        return Math.max(top[0] - top[from], Math.min(by, top[n] + height[n] - height[from] - top[from]));
    }
}

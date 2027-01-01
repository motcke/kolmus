package dev.mordechai.kolmus;
/** Where a dragged row goes. */
public class PlaceTest {
    static int bad = 0;
    static void eq(Object got, Object want) { if (!got.equals(want)) { bad++; System.out.println("BAD " + got + " want " + want + "  " + new Throwable().getStackTrace()[1]); } }
    static String shifts(int[] t, int[] h, int from, int to) { StringBuilder b = new StringBuilder(); for (int i = 0; i < t.length; i++) b.append(i > 0 ? " " : "").append(Place.shift(t, h, from, to, i)); return b.toString(); }

    public static void main(String[] x) {
        int[] t = {0, 60, 120, 180}, h = {54, 54, 54, 54};
        eq(Place.of(t, h, 0, 0), 0); eq(Place.of(t, h, 0, 33), 0); eq(Place.of(t, h, 0, 34), 1); eq(Place.of(t, h, 0, 100), 2); eq(Place.of(t, h, 0, 999), 3);
        eq(Place.of(t, h, 3, -33), 3); eq(Place.of(t, h, 3, -34), 2); eq(Place.of(t, h, 3, -999), 0); eq(Place.of(t, h, 1, 34), 2); eq(Place.of(t, h, 1, -34), 0);
        eq(shifts(t, h, 0, 0), "0 0 0 0"); eq(shifts(t, h, 0, 2), "120 -60 -60 0"); eq(shifts(t, h, 3, 1), "0 60 60 -120"); eq(shifts(t, h, 2, 3), "0 0 60 -60");
        eq(Place.within(t, h, 1, -500), -60f); eq(Place.within(t, h, 1, 500), 120f); eq(Place.within(t, h, 1, 7), 7f);
        eq(Place.of(new int[] {0}, new int[] {54}, 0, 99), 0); eq(Place.within(new int[] {0}, new int[] {54}, 0, 99), 0f);
        // a long name takes two lines: whatever goes where, the rows end up one under the other with the same space
        int[] t2 = {0, 60, 160, 220}, h2 = {54, 94, 54, 30};
        for (int from = 0; from < 4; from++) for (int to = 0; to < 4; to++) {
            java.util.List<Integer> l = new java.util.ArrayList<>(java.util.Arrays.asList(0, 1, 2, 3)); l.remove(from); l.add(to, from);
            int y = 0;
            for (int i : l) { eq(t2[i] + Place.shift(t2, h2, from, to, i), y); y += h2[i] + 6; }
        }
        System.out.println(bad == 0 ? "PLACE GOOD" : bad + " BAD");
        if (bad > 0) System.exit(1);
    }
}

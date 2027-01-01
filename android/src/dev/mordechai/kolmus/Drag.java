package dev.mordechai.kolmus;

import android.animation.Animator;
import android.animation.AnimatorListenerAdapter;
import android.graphics.Canvas;
import android.graphics.ColorFilter;
import android.graphics.Paint;
import android.graphics.PixelFormat;
import android.graphics.drawable.Drawable;
import android.view.HapticFeedbackConstants;
import android.view.MotionEvent;
import android.view.View;
import android.view.ViewGroup;
import android.widget.ScrollView;

/**
 * Puts the rows of a column in another order by dragging. A row is taken by its handle and follows the finger, the others
 * make room for it, and near the top and the bottom of the screen the page scrolls under it.
 */
final class Drag implements View.OnTouchListener, Runnable {
    interface Done { void moved(int from, int to); }
    private static final int QUICK = 150;   // milliseconds

    private final ViewGroup column;
    private final ScrollView page;
    private final int rows, edge, step, lift;
    private final Done done;
    private View handle, row;   // what is dragged now; the row stays until it is in its place
    private View[] all;
    private int[] top, height;
    private int from, to, scrolled;
    private float start, finger;

    /** The first `rows` children of `column` are the rows; `dp` is the size of one. */
    Drag(ViewGroup column, int rows, ScrollView page, float dp, Done done) {
        this.column = column; this.rows = rows; this.page = page; this.done = done;
        edge = Math.round(96 * dp); step = Math.round(9 * dp); lift = Math.round(8 * dp);
    }

    @Override public boolean onTouch(View v, MotionEvent e) {
        switch (e.getActionMasked()) {
            case MotionEvent.ACTION_DOWN:
                if (row != null) return false;
                take(v, e.getRawY());
                return true;
            case MotionEvent.ACTION_MOVE:
                if (v != handle) return true;
                finger = e.getRawY();
                follow();
                v.removeCallbacks(this);
                v.postOnAnimation(this);
                return true;
            case MotionEvent.ACTION_POINTER_UP:
                if (e.getActionIndex() > 0) return true;   // the finger that drags is still there
            case MotionEvent.ACTION_UP:
                if (v == handle) drop(to);
                return true;
            case MotionEvent.ACTION_CANCEL:
                if (v == handle) drop(from);
                return true;
            default:
                return true;
        }
    }

    private void take(View v, float y) {
        handle = v; row = (View) v.getParent();
        from = to = column.indexOfChild(row);
        all = new View[rows]; top = new int[rows]; height = new int[rows];
        for (int i = 0; i < rows; i++) { all[i] = column.getChildAt(i); top[i] = all[i].getTop(); height[i] = all[i].getHeight(); }
        start = finger = y; scrolled = page.getScrollY();
        v.getParent().requestDisallowInterceptTouchEvent(true);   // the page does not scroll by this finger
        v.performHapticFeedback(HapticFeedbackConstants.VIRTUAL_KEY);
        row.setPressed(false); row.setActivated(true);
        row.animate().translationZ(lift).scaleX(1.02f).scaleY(1.02f).setDuration(QUICK);
    }

    /** How far the finger went on the page, which may have scrolled meanwhile. */
    private float went() { return finger - start + page.getScrollY() - scrolled; }

    private void follow() {
        float by = Place.within(top, height, from, went());
        row.setTranslationY(by);
        int now = Place.of(top, height, from, by);
        if (now == to) return;
        to = now;
        handle.performHapticFeedback(HapticFeedbackConstants.CLOCK_TICK);
        for (int i = 0; i < rows; i++) if (i != from) all[i].animate().translationY(Place.shift(top, height, from, to, i)).setDuration(QUICK);
    }

    /** Scrolls while the finger is near an edge that it went towards, as long as there are rows there. */
    @Override public void run() {
        if (handle == null) return;
        int[] at = new int[2];
        page.getLocationOnScreen(at);
        float above = at[1] + edge - finger, below = finger - (at[1] + page.getHeight() - edge), by = went();
        int way = above > 0 && finger < start - lift && by > Place.within(top, height, from, by) - 1 ? -1
                : below > 0 && finger > start + lift && by < Place.within(top, height, from, by) + 1 ? 1 : 0;
        if (way == 0) return;
        int was = page.getScrollY();
        page.scrollBy(0, way * Math.max(1, Math.round(step * Math.min(1, Math.max(above, below) / edge))));
        if (page.getScrollY() == was) return;
        follow();
        handle.postOnAnimation(this);
    }

    private void drop(final int place) {
        handle.removeCallbacks(this);
        handle = null;
        for (int i = 0; i < rows; i++) if (i != from) all[i].animate().translationY(Place.shift(top, height, from, place, i)).setDuration(QUICK);
        final View it = row;
        it.animate().translationY(Place.shift(top, height, from, place, from)).translationZ(0).scaleX(1).scaleY(1).setDuration(QUICK).setListener(new AnimatorListenerAdapter() {
            @Override public void onAnimationEnd(Animator a) {
                it.animate().setListener(null);
                it.setActivated(false);
                row = null;
                if (place != from) done.moved(from, place);
            }
        });
    }

    /** Three lines: what a row is taken by. */
    static final class Handle extends Drawable {
        private final Paint p = new Paint(Paint.ANTI_ALIAS_FLAG);
        private final float dp;
        Handle(int color, float dp) { this.dp = dp; p.setColor(color); p.setStrokeWidth(2 * dp); p.setStrokeCap(Paint.Cap.ROUND); }
        @Override public void draw(Canvas c) {
            float x = getBounds().exactCenterX(), y = getBounds().exactCenterY();
            for (int i = -1; i <= 1; i++) c.drawLine(x - 8 * dp, y + i * 5 * dp, x + 8 * dp, y + i * 5 * dp, p);
        }
        @Override public void setAlpha(int a) { p.setAlpha(a); }
        @Override public void setColorFilter(ColorFilter f) { p.setColorFilter(f); }
        @Override public int getOpacity() { return PixelFormat.TRANSLUCENT; }
    }
}

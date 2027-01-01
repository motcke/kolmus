package dev.mordechai.kolmus;

import android.Manifest;
import android.content.Context;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.graphics.Canvas;
import android.graphics.Paint;
import android.graphics.Path;
import android.graphics.PixelFormat;
import android.graphics.Point;
import android.graphics.RectF;
import android.graphics.drawable.GradientDrawable;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.os.SystemClock;
import android.text.SpannableString;
import android.text.Spanned;
import android.text.style.ForegroundColorSpan;
import android.util.Log;
import android.view.Gravity;
import android.view.HapticFeedbackConstants;
import android.view.MotionEvent;
import android.view.View;
import android.view.WindowManager;
import android.view.accessibility.AccessibilityNodeInfo;
import android.widget.LinearLayout;
import android.widget.TextView;

/**
 * The bubble above the keyboard. Tap: speak freely, tap again (the same spot) to insert, or X to drop. Hold: speak
 * while holding, let go to insert. Drag: move it. The words show above it as they are heard. The small
 * label on its shoulder goes around the languages: all of them together, then each one alone.
 */
final class Bubble implements Engine.Listener {
    private static final int INK = 0xFF1D1A13, SUN = 0xFFFFCF33, RED = 0xFFFF5A4D, WHITE = 0xFFFFFFFF;
    private static final int IDLE = 0, PRESSED = 1, HOLD = 2, FREE = 3, BUSY = 4;
    private static final int SIZE = 54, STRIP = 36, LONG = 210, HELD = 150, GAP = 6, EDGE = 8, HOLD_MS = 280;
    // the language label: it sits on the bubble and adds nothing to its width, so it hides no more of the text beside it
    private static final int LABEL = 20, RISE = 15, REACH = 23;   // its height, how far it stands above, and the touch area from the top

    private final BubbleService service;
    private final Prefs prefs;
    private final Engine engine;
    private final Target target;
    private final Handler main = new Handler(Looper.getMainLooper());
    private final WindowManager wm;
    private final WindowManager.LayoutParams at, noteAt;
    private final TextView note;
    private final LinearLayout root;
    private final TextView words;
    private final Bar bar;
    private final float dp;

    private int state = IDLE, keyboard = -1;
    private boolean attached, wanted;
    private boolean told;   // that the chosen microphone is not connected. Once is enough, until it is back
    private Engine.Take take;

    Bubble(BubbleService s, Prefs p, Engine e, Target t) {
        service = s; prefs = p; engine = e; target = t;
        dp = s.getResources().getDisplayMetrics().density;
        wm = (WindowManager) s.getSystemService(Context.WINDOW_SERVICE);

        words = new TextView(s) {
            // when there is more than fits, the end is what matters
            @Override protected void onLayout(boolean changed, int l, int t, int r, int b) {
                super.onLayout(changed, l, t, r, b);
                if (getLayout() != null) scrollTo(0, Math.max(0, getLayout().getHeight() - (getHeight() - getPaddingTop() - getPaddingBottom())));
            }
        };
        words.setTextColor(WHITE);
        words.setTextSize(17);
        words.setMaxLines(6);
        words.setGravity(Gravity.BOTTOM | Gravity.START);
        words.setTextAlignment(View.TEXT_ALIGNMENT_TEXT_START);
        words.setPadding(px(14), px(9), px(14), px(9));
        words.setBackground(dark());
        words.setVisibility(View.GONE);

        bar = new Bar(s);
        root = new LinearLayout(s);
        root.setOrientation(LinearLayout.VERTICAL);
        root.setLayoutDirection(View.LAYOUT_DIRECTION_LTR);
        LinearLayout.LayoutParams wl = new LinearLayout.LayoutParams(-2, -2);
        wl.bottomMargin = px(GAP);
        root.addView(words, wl);
        root.addView(bar, new LinearLayout.LayoutParams(-2, -2));

        at = window(WindowManager.LayoutParams.FLAG_NOT_TOUCH_MODAL);

        note = new TextView(s);
        note.setTextColor(WHITE);
        note.setTextSize(16);
        note.setPadding(px(16), px(11), px(16), px(11));
        note.setBackground(dark());
        note.setAccessibilityLiveRegion(View.ACCESSIBILITY_LIVE_REGION_POLITE);
        noteAt = window(WindowManager.LayoutParams.FLAG_NOT_TOUCHABLE);
    }

    private GradientDrawable dark() {
        GradientDrawable d = new GradientDrawable();
        d.setColor(0xF01D1A13); d.setCornerRadius(px(16));
        return d;
    }

    private WindowManager.LayoutParams window(int flag) {
        WindowManager.LayoutParams at = new WindowManager.LayoutParams(-2, -2, WindowManager.LayoutParams.TYPE_ACCESSIBILITY_OVERLAY,
                WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE | flag
                        | WindowManager.LayoutParams.FLAG_LAYOUT_IN_SCREEN | WindowManager.LayoutParams.FLAG_LAYOUT_NO_LIMITS,
                PixelFormat.TRANSLUCENT);
        at.gravity = Gravity.TOP | Gravity.LEFT;
        at.setTitle(service.getString(R.string.app));
        // Whole-screen coordinates, like the keyboard's bounds: newer than the jar this is compiled against, so by name
        try { WindowManager.LayoutParams.class.getMethod("setFitInsetsTypes", int.class).invoke(at, 0); } catch (Exception x) { Log.w("Kolmus", x); }
        try { WindowManager.LayoutParams.class.getField("layoutInDisplayCutoutMode").setInt(at, 3); } catch (Exception x) { Log.w("Kolmus", x); }
        return at;
    }

    private int px(float v) { return Math.round(v * dp); }

    // ---------- where it is ----------

    void show(int keyboardTop) {
        wanted = true;
        if (!bar.dragging) { keyboard = keyboardTop; place(); }
    }

    void hide() {
        wanted = false;
        if (state != IDLE || !attached) return;   // a dictation goes on; it hides when that is over
        try { wm.removeView(root); } catch (RuntimeException e) { Log.w("Kolmus", e); }
        attached = false;
    }

    void destroy() {
        if (take != null) take.cancel();
        take = null;
        main.removeCallbacksAndMessages(null);
        unsay.run();
        state = IDLE;
        hide();
    }

    /** Fits the window to its content: the bar keeps its edge and its height above the keyboard, words go above it. */
    private void place() {
        Point screen = screen();
        words.setWidth(Math.min(px(420), screen.x - px(2 * EDGE)));   // one width, so the panel does not jump while words come
        boolean right = prefs.right();
        ((LinearLayout.LayoutParams) words.getLayoutParams()).gravity = right ? Gravity.RIGHT : Gravity.LEFT;
        ((LinearLayout.LayoutParams) bar.getLayoutParams()).gravity = right ? Gravity.RIGHT : Gravity.LEFT;
        // the strip is slimmer than its view, and the words sit right above what is seen
        ((LinearLayout.LayoutParams) words.getLayoutParams()).bottomMargin = px(state == HOLD || state == FREE ? GAP - (SIZE - STRIP) / 2f : GAP);
        int any = View.MeasureSpec.makeMeasureSpec(0, View.MeasureSpec.UNSPECIFIED);
        root.requestLayout();
        root.measure(any, any);
        at.width = root.getMeasuredWidth();
        at.height = root.getMeasuredHeight();
        int bottom = Math.max(px(40) + px(SIZE), Math.min(screen.y - px(EDGE), keyboard - px(prefs.above())));
        at.x = right ? screen.x - at.width - px(EDGE) : px(EDGE);
        at.y = Math.max(0, bottom - at.height);
        put();
    }

    private void put() {
        try {
            if (attached) wm.updateViewLayout(root, at); else { wm.addView(root, at); attached = true; }
        } catch (RuntimeException e) { Log.w("Kolmus", "overlay", e); attached = false; }
    }

    @SuppressWarnings("deprecation") private Point screen() {
        Point p = new Point();
        wm.getDefaultDisplay().getRealSize(p);
        return p;
    }

    private void become(int s) {
        state = s;
        if (s == IDLE) { words.setText(""); words.setVisibility(View.GONE); }
        else if (words.getVisibility() == View.GONE) {
            tell(service.getString(R.string.listening)); words.setVisibility(View.VISIBLE);
        }
        bar.changed();
        if (s == IDLE && !wanted) hide(); else if (attached) place();
    }

    /** For a few seconds, above the bubble. Not a Toast: from Android 13 one is not shown over other apps, unless the app may send notifications. */
    void say(String text) {
        unsay.run();
        note.setText(text);
        note.setTextDirection(Screen.rtl(service) ? View.TEXT_DIRECTION_RTL : View.TEXT_DIRECTION_LTR);
        Point screen = screen();
        note.measure(View.MeasureSpec.makeMeasureSpec(Math.min(px(420), screen.x - px(2 * EDGE)), View.MeasureSpec.AT_MOST), View.MeasureSpec.makeMeasureSpec(0, View.MeasureSpec.UNSPECIFIED));
        noteAt.width = note.getMeasuredWidth();
        noteAt.height = note.getMeasuredHeight();
        noteAt.x = (screen.x - noteAt.width) / 2;
        noteAt.y = Math.max(px(32), (attached ? at.y - px(GAP) : screen.y - px(90)) - noteAt.height);
        try { wm.addView(note, noteAt); } catch (RuntimeException e) { Log.w("Kolmus", "overlay", e); return; }
        main.postDelayed(unsay, 2000 + 50 * text.length());
    }
    private void say(int text) { say(service.getString(text)); }
    private final Runnable unsay = new Runnable() {
        @Override public void run() {
            main.removeCallbacks(this);
            if (note.getParent() != null) try { wm.removeViewImmediate(note); } catch (RuntimeException e) { Log.w("Kolmus", e); }
        }
    };

    /** Languages or looks changed in the app. */
    void settings() { bar.changed(); if (attached && state == IDLE) place(); }

    // ---------- a dictation ----------

    private boolean begin() {
        if (service.checkSelfPermission(Manifest.permission.RECORD_AUDIO) != PackageManager.PERMISSION_GRANTED) {
            say(R.string.need_mic);
            service.startActivity(new Intent(service, MainActivity.class).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK));
            return false;
        }
        if (prefs.order().isEmpty()) {
            say(R.string.no_language_how);
            service.startActivity(new Intent(service, MainActivity.class).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK));
            return false;
        }
        // what is said goes by its own letters, and what has none by the language of the app
        words.setTextDirection(Screen.rtl(service) ? View.TEXT_DIRECTION_FIRST_STRONG_RTL : View.TEXT_DIRECTION_FIRST_STRONG_LTR);
        bar.clearWave();
        take = engine.start(prefs.choice(), Text.context(prefs.dictionary()), this);
        target.aim();
        return true;
    }

    private void drop() {
        if (take != null) take.cancel();
        take = null;
        become(IDLE);
    }

    /** Stops listening and inserts what was said. */
    void finish() {
        if (state != HOLD && state != FREE) return;
        take.finish();
        become(BUSY);
    }

    /** In place of the text, until there is some. */
    private void tell(String s) { words.setText(gray(s, s.length())); }

    @Override public void waiting(String mic) {
        if (state == IDLE) return;
        tell(service.getString(R.string.mic_connecting, mic));
        if (state != PRESSED) place();
    }

    @Override public void recording(String missing) {
        if (state == IDLE) return;
        tell(service.getString(R.string.listening));
        if (state != PRESSED) place();
        if (missing != null && !told) say(service.getString(R.string.mic_instead, missing));
        told = missing != null;
    }

    @Override public void level(float loud) { bar.level(loud); }

    @Override public void heard(String soFar, int fresh) {
        if (state == IDLE) return;
        String s = polish(soFar);
        if (s.isEmpty()) return;
        words.setText(gray(s, Math.min(fresh, s.length())));
        words.setVisibility(View.VISIBLE);
        if (state != PRESSED) place();
    }

    /** The last n characters gray: words that may still change. */
    private static CharSequence gray(String s, int n) {
        SpannableString t = new SpannableString(s);
        t.setSpan(new ForegroundColorSpan(0xFFB9B09A), s.length() - n, s.length(), Spanned.SPAN_EXCLUSIVE_EXCLUSIVE);
        return t;
    }

    private String polish(String s) { return Text.polish(s, prefs.dictionary(), prefs.fillers(), prefs.commands(), prefs.choice()); }

    @Override public void done(String heard, boolean mute) {
        over(polish(heard), service.getString(mute ? R.string.mic_mute : R.string.no_speech), "");
    }

    @Override public void failed(String why, String heard) { over(polish(heard), why, why); }

    /** Writes the text. What to say when there is none, and when there is some. */
    private void over(String text, String none, String some) {
        take = null;
        if (text.isEmpty()) {
            say(none);
        } else {
            prefs.remember(text);
            int where = 0;
            if (target.moved()) { Target.copy(service, text); where = R.string.moved; }
            else if (!target.write(text)) where = R.string.no_field;
            String s = where == 0 ? some : (some + " " + service.getString(where)).trim();
            if (!s.isEmpty()) say(s);
        }
        become(IDLE);
        service.soon();
    }

    // ---------- the bar itself ----------

    private final class Bar extends View {
        private final Paint fill = new Paint(Paint.ANTI_ALIAS_FLAG), line = new Paint(Paint.ANTI_ALIAS_FLAG);
        private final RectF r = new RectF(), r2 = new RectF();
        private final Path shape = new Path(), label = new Path();
        private final float[] wave = new float[36];
        boolean dragging;
        private boolean onMain;
        private float downX, downY;
        private int startX, startY;
        private final Runnable hold = new Runnable() {
            @Override public void run() {
                if (state != PRESSED) return;
                performHapticFeedback(HapticFeedbackConstants.LONG_PRESS);
                become(HOLD);
            }
        };

        Bar(Context c) {
            super(c);
            line.setStyle(Paint.Style.STROKE);
            line.setStrokeCap(Paint.Cap.ROUND);
            line.setStrokeJoin(Paint.Join.ROUND);
            changed();
        }

        void changed() {
            boolean listens = state == HOLD || state == FREE;
            setContentDescription(listens ? service.getString(R.string.listening) : service.getString(R.string.dictation) + (chip() ? ", " + Lang.brief(prefs.choice(), service.getString(R.string.all)) : ""));
            requestLayout(); invalidate();
        }
        void clearWave() { java.util.Arrays.fill(wave, 0); }
        void level(float v) {
            System.arraycopy(wave, 1, wave, 0, wave.length - 1);
            wave[wave.length - 1] = v;
            invalidate();
        }

        private boolean chip() { return state <= PRESSED && prefs.circle().size() > 1; }
        private float w() { return state == FREE ? LONG : state == HOLD ? HELD : SIZE; }

        @Override protected void onMeasure(int a, int b) { setMeasuredDimension(px(w()), px(chip() ? SIZE + RISE : SIZE)); }

        /** The middle of the round button at the screen's edge: the bubble, and "insert" while speaking. */
        private float mainX() { return prefs.right() ? getWidth() - px(SIZE / 2f) : px(SIZE / 2f); }
        private float farX(float size) { return prefs.right() ? px(size / 2) : getWidth() - px(size / 2); }

        @Override protected void onDraw(Canvas c) {
            float half = px(SIZE) / 2f, cy = getHeight() - half, mx = mainX();
            if (state == FREE || state == HOLD) {
                // a slim strip in the middle of the view; above and below it is still room for the finger
                float slim = px(STRIP) / 2f, end = prefs.right() ? getWidth() - slim : slim, far = getWidth() - end;
                fill.setColor(INK);
                r.set(0, cy - slim, getWidth(), cy + slim);
                c.drawRoundRect(r, slim, slim, fill);
                fill.setColor(state == FREE ? SUN : RED);
                c.drawCircle(end, cy, slim - px(3.5f), fill);
                c.save();
                c.scale(.78f, .78f, end, cy);
                if (state == FREE) check(c, end, cy); else mic(c, end, cy, INK, 0);
                c.restore();
                if (state == FREE) { c.save(); c.scale(.78f, .78f, far, cy); cross(c, far, cy); c.restore(); }
                float button = px(STRIP + 5), empty = state == FREE ? button : px(16);
                float left = prefs.right() ? empty : button, right = getWidth() - (prefs.right() ? button : empty);
                float step = (right - left) / wave.length;
                line.setColor(WHITE); line.setStrokeWidth(step * .5f);
                for (int i = 0; i < wave.length; i++) {
                    float x = left + step * (i + .5f), h = px(1) + wave[i] * px(10);
                    c.drawLine(x, cy - h, x, cy + h, line);
                }
                return;
            }
            // waiting, the black is see-through as the user chose, and the yellow stays strong with a black edge
            float solid = state == IDLE && !dragging ? prefs.solid() / 100f : 1;
            String name = chip() ? Lang.brief(prefs.choice(), service.getString(R.string.all)) : null;
            shape.rewind();
            shape.addCircle(mx, cy, half - px(1), Path.Direction.CW);
            if (name != null) {
                // the label is on the shoulder at the screen's edge, away from the text
                fill.setTextSize(px(12)); fill.setTextAlign(Paint.Align.CENTER); fill.setFakeBoldText(true);
                float wide = Math.min(getWidth(), Math.max(px(26), fill.measureText(name) + px(12)));
                if (prefs.right()) r.set(getWidth() - wide, 0, getWidth(), px(LABEL)); else r.set(0, 0, wide, px(LABEL));
                label.rewind();
                label.addRoundRect(r, px(LABEL) / 2f, px(LABEL) / 2f, Path.Direction.CW);
                shape.op(label, Path.Op.UNION);   // one shape: where they meet it is not twice as dark
            }
            fill.setColor(alpha(INK, solid));
            c.drawPath(shape, fill);
            line.setColor(alpha(WHITE, solid / 3)); line.setStrokeWidth(px(1));
            c.drawPath(shape, line);
            if (state == BUSY) {
                line.setColor(SUN); line.setStrokeWidth(px(4));
                float q = px(13), turn = (SystemClock.uptimeMillis() % 900) * 360f / 900;
                r.set(mx - q, cy - q, mx + q, cy + q);
                c.drawArc(r, turn, 270, false, line);
                postInvalidateOnAnimation();
                return;
            }
            mic(c, mx, cy, INK, 3);
            mic(c, mx, cy, SUN, 0);
            if (name != null) {
                float y = r.centerY() + px(4.3f);   // r is still the label
                fill.setColor(INK); fill.setStyle(Paint.Style.STROKE); fill.setStrokeWidth(px(3)); fill.setStrokeJoin(Paint.Join.ROUND);
                c.drawText(name, r.centerX(), y, fill);
                fill.setColor(SUN); fill.setStyle(Paint.Style.FILL);
                c.drawText(name, r.centerX(), y, fill);
            }
        }

        private int alpha(int color, float a) { return (Math.round(255 * a) << 24) | (color & 0xFFFFFF); }

        /** `more`: how much wider than the microphone itself, for its edge. */
        private void mic(Canvas c, float x, float y, int color, float more) {
            fill.setColor(color); line.setColor(color); line.setStrokeWidth(px(2.6f + more));
            float e = px(more / 2);
            r2.set(x - px(4.5f) - e, y - px(13) - e, x + px(4.5f) + e, y + px(3) + e);
            c.drawRoundRect(r2, px(4.5f) + e, px(4.5f) + e, fill);
            r2.set(x - px(9), y - px(9), x + px(9), y + px(8));
            c.drawArc(r2, 15, 150, false, line);
            c.drawLine(x, y + px(8), x, y + px(13), line);
        }
        private void check(Canvas c, float x, float y) {
            line.setColor(INK); line.setStrokeWidth(px(3.6f));
            c.drawLine(x - px(8), y + px(1), x - px(2), y + px(7), line);
            c.drawLine(x - px(2), y + px(7), x + px(9), y - px(6), line);
        }
        private void cross(Canvas c, float x, float y) {
            line.setColor(0xCCFFFFFF); line.setStrokeWidth(px(3));
            c.drawLine(x - px(6), y - px(6), x + px(6), y + px(6), line);
            c.drawLine(x - px(6), y + px(6), x + px(6), y - px(6), line);
        }

        // ---- without touching it: for screen readers, switches and voice commands, which know nothing of where a finger is ----

        @Override public void onInitializeAccessibilityNodeInfo(AccessibilityNodeInfo i) {
            super.onInitializeAccessibilityNodeInfo(i);
            i.setClassName("android.widget.Button");
            i.setEnabled(state != BUSY);
            boolean listens = state == HOLD || state == FREE;
            i.setClickable(listens || state == IDLE);
            if (listens || state == IDLE) i.addAction(new AccessibilityNodeInfo.AccessibilityAction(AccessibilityNodeInfo.ACTION_CLICK, service.getString(listens ? R.string.bubble_insert : R.string.bubble_start)));
            if (listens) i.addAction(new AccessibilityNodeInfo.AccessibilityAction(R.id.cancel, service.getString(R.string.cancel)));
            if (state == IDLE && chip()) i.addAction(new AccessibilityNodeInfo.AccessibilityAction(R.id.language, service.getString(R.string.bubble_language)));
        }

        @Override public boolean performAccessibilityAction(int action, Bundle with) {
            boolean listens = state == HOLD || state == FREE;
            if (action == AccessibilityNodeInfo.ACTION_CLICK && state == IDLE) { if (begin()) become(FREE); return true; }
            if (action == AccessibilityNodeInfo.ACTION_CLICK && listens) { finish(); return true; }
            if (action == R.id.cancel && listens) { drop(); return true; }
            if (action == R.id.language && state == IDLE && chip()) { language(); return true; }
            return super.performAccessibilityAction(action, with);
        }

        private void language() {
            prefs.next();
            engine.warm(prefs.choice());
            changed();
        }

        @Override public boolean onTouchEvent(MotionEvent e) {
            switch (e.getActionMasked()) {
                case MotionEvent.ACTION_DOWN:
                    downX = e.getRawX(); downY = e.getRawY(); startX = at.x; startY = at.y; dragging = false;
                    onMain = Math.abs(e.getX() - mainX()) <= px(SIZE) / 2f + px(2) && !(chip() && e.getY() < px(REACH));
                    if (state == IDLE && onMain && begin()) {
                        // listening starts with the touch, so the first word is not cut
                        state = PRESSED;
                        invalidate();
                        performHapticFeedback(HapticFeedbackConstants.KEYBOARD_TAP);
                        main.postDelayed(hold, HOLD_MS);
                    }
                    return true;
                case MotionEvent.ACTION_MOVE:
                    float dx = e.getRawX() - downX, dy = e.getRawY() - downY;
                    if (!dragging && state <= PRESSED && Math.hypot(dx, dy) > px(12)) {
                        main.removeCallbacks(hold);
                        dragging = true;
                        if (state == PRESSED) drop(); else invalidate();
                    }
                    if (dragging) { at.x = startX + Math.round(dx); at.y = startY + Math.round(dy); put(); }
                    return true;
                case MotionEvent.ACTION_UP:
                    main.removeCallbacks(hold);
                    if (dragging) settle();
                    else if (state == PRESSED) become(FREE);
                    else if (state == HOLD) finish();
                    else if (state == FREE && onMain) { performHapticFeedback(HapticFeedbackConstants.KEYBOARD_TAP); finish(); }
                    else if (state == FREE && Math.abs(e.getX() - farX(SIZE)) <= px(SIZE) / 2f) drop();
                    else if (state == IDLE && !onMain && chip()) {
                        performHapticFeedback(HapticFeedbackConstants.KEYBOARD_TAP);
                        language();
                    }
                    return true;
                case MotionEvent.ACTION_CANCEL:
                    main.removeCallbacks(hold);
                    if (dragging) settle(); else if (state == PRESSED) drop(); else if (state == HOLD) finish();
                    return true;
            }
            return true;
        }

        /** Let go after a drag: to the nearer edge, at this height above the keyboard. */
        private void settle() {
            dragging = false;
            boolean right = at.x + at.width / 2 > screen().x / 2;
            prefs.place(right, Math.round((keyboard - (at.y + at.height)) / dp));
            place();
            changed();
        }
    }
}

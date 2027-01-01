package dev.mordechai.kolmus;

import android.accessibilityservice.AccessibilityService;
import android.accessibilityservice.InputMethod;
import android.util.Log;
import android.view.inputmethod.EditorInfo;
import android.view.inputmethod.SurroundingText;
import java.lang.reflect.Method;

/**
 * Typing the way a keyboard does, which Android gives accessibility services from version 13. On older phones these
 * classes do not exist, so nothing here may be touched there: every use is behind Target.IME.
 */
final class Ime extends InputMethod {
    private static Method getInputMethod;
    static {
        // public since Android 13; by name, because the jar this app is compiled against is older
        try { getInputMethod = AccessibilityService.class.getMethod("getInputMethod"); }
        catch (NoSuchMethodException e) { Log.w("Kolmus", e); }
    }
    private final BubbleService service;

    Ime(BubbleService s) { super(s); service = s; }
    @Override public void onStartInput(EditorInfo info, boolean restarting) { super.onStartInput(info, restarting); service.soon(); }
    @Override public void onFinishInput() { super.onFinishInput(); service.soon(); }

    private static InputMethod of(AccessibilityService s) {
        try {
            InputMethod m = getInputMethod == null ? null : (InputMethod) getInputMethod.invoke(s);
            return m != null && m.getCurrentInputStarted() ? m : null;
        } catch (ReflectiveOperationException e) { return null; }
    }

    /** What the active field says about itself, or null. */
    static EditorInfo field(AccessibilityService s) {
        InputMethod m = of(s);
        return m == null ? null : m.getCurrentInputEditorInfo();
    }

    static boolean type(AccessibilityService s, String text) {
        InputMethod m = of(s);
        AccessibilityInputConnection c = m == null ? null : m.getCurrentInputConnection();
        if (c == null) return false;
        SurroundingText t = c.getSurroundingText(1, 0, 0);
        CharSequence before = t == null ? "" : t.getText().subSequence(0, Math.max(0, Math.min(t.getSelectionStart(), t.getText().length())));
        c.commitText(Text.join(before, text), 1, null);
        return true;
    }
}

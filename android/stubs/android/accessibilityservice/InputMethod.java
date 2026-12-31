package android.accessibilityservice;
import android.view.inputmethod.*;
public class InputMethod {
    public InputMethod(AccessibilityService s) {}
    public void onStartInput(EditorInfo info, boolean restarting) {}
    public void onFinishInput() {}
    public final boolean getCurrentInputStarted() { return false; }
    public final EditorInfo getCurrentInputEditorInfo() { return null; }
    public final AccessibilityInputConnection getCurrentInputConnection() { return null; }
    public final class AccessibilityInputConnection {
        public void commitText(CharSequence text, int newCursorPosition, TextAttribute a) {}
        public SurroundingText getSurroundingText(int before, int after, int flags) { return null; }
    }
}

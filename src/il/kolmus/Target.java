package il.kolmus;

import android.accessibilityservice.AccessibilityService;
import android.content.ClipData;
import android.content.ClipboardManager;
import android.content.Context;
import android.os.Build;
import android.os.Bundle;
import android.text.InputType;
import android.view.accessibility.AccessibilityNodeInfo;
import android.view.inputmethod.EditorInfo;

/** The text field that has the cursor, in whatever app. */
final class Target {
    /** Android 13 and later: type like a keyboard (Ime). Before: change the field's text, or paste. */
    static final boolean IME = Build.VERSION.SDK_INT >= 33;
    private final AccessibilityService service;

    Target(AccessibilityService s) { service = s; }

    private AccessibilityNodeInfo focused() { return service.findFocus(AccessibilityNodeInfo.FOCUS_INPUT); }

    /** False for passwords, numbers, phones and dates. */
    boolean wantsText() {
        EditorInfo info = IME ? Ime.field(service) : null;
        if (info != null) return text(info.inputType);
        AccessibilityNodeInfo n = focused();
        return n == null || !n.isPassword() && text(n.getInputType());
    }

    private static boolean text(int type) {
        int kind = type & InputType.TYPE_MASK_CLASS, variation = type & InputType.TYPE_MASK_VARIATION;
        if (kind == InputType.TYPE_CLASS_TEXT)
            return variation != InputType.TYPE_TEXT_VARIATION_PASSWORD && variation != InputType.TYPE_TEXT_VARIATION_VISIBLE_PASSWORD
                    && variation != InputType.TYPE_TEXT_VARIATION_WEB_PASSWORD;
        return kind == 0;   // terminals, games and some web pages say nothing
    }

    /** Puts text at the cursor. False: no field took it, and it is on the clipboard instead. */
    boolean write(String text) {
        if (IME && wantsText() && Ime.type(service, text)) return true;
        AccessibilityNodeInfo n = focused();
        boolean field = n != null && n.isEditable() && wantsText();
        // web pages say yes to a new text and may ignore it, or lose their formatting: there, paste
        if (field && !IME && !n.getExtras().containsKey("AccessibilityNodeInfo.chromeRole") && replace(n, text)) return true;
        String joined = text;
        if (field && !IME) {
            String old = hint(n) || n.getText() == null ? "" : n.getText().toString();
            int at = n.getTextSelectionStart();
            joined = Text.join(at >= 0 && at <= old.length() ? old.substring(0, at) : old, text);
        }
        copy(service, joined);
        return field && n.performAction(AccessibilityNodeInfo.ACTION_PASTE);
    }

    private static boolean replace(AccessibilityNodeInfo n, String text) {
        String old = hint(n) || n.getText() == null ? "" : n.getText().toString();
        int[] cursor = new int[1];
        String now = Text.splice(old, n.getTextSelectionStart(), n.getTextSelectionEnd(), text, cursor);
        Bundle b = new Bundle();
        b.putCharSequence(AccessibilityNodeInfo.ACTION_ARGUMENT_SET_TEXT_CHARSEQUENCE, now);
        if (!n.performAction(AccessibilityNodeInfo.ACTION_SET_TEXT, b)) return false;
        b = new Bundle();
        b.putInt(AccessibilityNodeInfo.ACTION_ARGUMENT_SELECTION_START_INT, cursor[0]);
        b.putInt(AccessibilityNodeInfo.ACTION_ARGUMENT_SELECTION_END_INT, cursor[0]);
        n.performAction(AccessibilityNodeInfo.ACTION_SET_SELECTION, b);
        return true;
    }

    /** Whether the field is empty and its text is only the gray hint (by name: newer than the jar). */
    private static boolean hint(AccessibilityNodeInfo n) {
        try { return (Boolean) AccessibilityNodeInfo.class.getMethod("isShowingHintText").invoke(n); }
        catch (ReflectiveOperationException e) { return false; }
    }

    static void copy(Context c, String text) {
        ((ClipboardManager) c.getSystemService(Context.CLIPBOARD_SERVICE)).setPrimaryClip(ClipData.newPlainText("קולמוס", text));
    }
}

package dev.mordechai.kolmus;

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

    private AccessibilityNodeInfo aim;
    /** A dictation starts: what is said is for the field that has the cursor now. */
    void aim() { aim = focused(); }
    /** Whether the cursor is in another field since then, as when the user went to another chat. Not known is no. */
    boolean moved() {
        AccessibilityNodeInfo now = aim == null ? null : focused();
        return now != null && !now.equals(aim);
    }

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
        if (field && !IME) {
            String old = n.getText() == null ? "" : n.getText().toString();
            int from = n.getTextSelectionStart(), to = n.getTextSelectionEnd();
            if (showsHint(n, old)) { old = ""; from = to = 0; }
            if (Text.known(old, from, to)) {
                // web pages say yes to a new text and may ignore it, or lose their formatting: there, paste
                if (!n.getExtras().containsKey("AccessibilityNodeInfo.chromeRole") && replace(n, old, from, to, text)) return true;
                text = Text.join(old.substring(0, Math.min(from, to)), text);
            }
        }
        copy(service, text);
        return field && n.performAction(AccessibilityNodeInfo.ACTION_PASTE);
    }

    private static boolean replace(AccessibilityNodeInfo n, String old, int from, int to, String text) {
        int[] cursor = new int[1];
        String now = Text.splice(old, from, to, text, cursor);
        Bundle b = new Bundle();
        b.putCharSequence(AccessibilityNodeInfo.ACTION_ARGUMENT_SET_TEXT_CHARSEQUENCE, now);
        if (!n.performAction(AccessibilityNodeInfo.ACTION_SET_TEXT, b)) return false;
        b = new Bundle();
        b.putInt(AccessibilityNodeInfo.ACTION_ARGUMENT_SELECTION_START_INT, cursor[0]);
        b.putInt(AccessibilityNodeInfo.ACTION_ARGUMENT_SELECTION_END_INT, cursor[0]);
        n.performAction(AccessibilityNodeInfo.ACTION_SET_SELECTION, b);
        return true;
    }

    /** Whether the field is empty and what it reports is only its gray hint (by name: newer than the jar). */
    private static boolean showsHint(AccessibilityNodeInfo n, String text) {
        try {
            if ((Boolean) AccessibilityNodeInfo.class.getMethod("isShowingHintText").invoke(n)) return true;
            Object hint = AccessibilityNodeInfo.class.getMethod("getHintText").invoke(n);
            return hint != null && text.equals(hint.toString());
        } catch (ReflectiveOperationException e) { return false; }
    }

    static void copy(Context c, String text) {
        ((ClipboardManager) c.getSystemService(Context.CLIPBOARD_SERVICE)).setPrimaryClip(ClipData.newPlainText(c.getString(R.string.app), text));
    }
}

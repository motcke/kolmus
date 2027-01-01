package dev.mordechai.kolmus;

import java.util.ArrayList;
import java.util.List;

/**
 * What the setup guide says, one page for every thing to do, and which page is next. GuideActivity shows it. The
 * words are in the strings.xml of res/values. No Android here, only the numbers of the words, so it runs in a plain JVM test.
 */
final class Guide {
    static final int WHY = 0, MIC = 1, ON = 2, BLOCKED = 3, TRY = 4, CHOOSE = 5;

    /** The app's texts, in the language of the phone. */
    interface Words { String get(int id, Object... with); }

    /** What the phone is, and what was already done. */
    static final class Phone {
        Words words;
        int sdk;
        boolean store;       // the app came from Google Play
        boolean apart;       // no language is inside the app, so the user is first asked which to bring
        boolean choose;      // and has not chosen yet
        boolean empty;       // none came yet
        boolean agreed, mic, on;
        boolean refused;     // the microphone, for good: Android does not ask again
        boolean stuck;       // the switch is on, but Android has not started the service
        boolean released;    // came back from releasing it after a block
        boolean tried;       // came back from the accessibility settings, and the service is not on
        /** From Android 13, an app that came from outside a store cannot be given accessibility until it is released. */
        boolean blocks() { return sdk >= 33 && !store; }
    }

    static final class Page {
        final int step;
        String title, go, other;
        /** In order: lines, with *stars* around what to look for on the screen, and pictures, as "@name". */
        final List<String> body = new ArrayList<String>();
        Page(int s, String t) { step = s; title = t; }
        Page add(String... lines) { for (String l : lines) body.add(l); return this; }
        /** go: the yellow button. other: the quiet one, or null. */
        Page keys(String g, String o) { go = g; other = o; return this; }
    }

    private Guide() {}

    // for the developer, who has to read reports from users of any language
    private static final String[] NAMES = {"agreeing to accessibility", "microphone", "turning it on", "releasing the block", "trying", "choosing languages"};
    /** What is known of a problem before the user says a word. Nothing that was dictated, and the user sees it all before sending. */
    static String report(int step, Phone p, String version, String model, String languages, int dictated, String crash) {
        Words w = p.words;
        StringBuilder b = new StringBuilder(w.get(R.string.report_happened)).append("\n\n\n").append(w.get(R.string.report_before));
        b.append("\n\n\n--- ").append(w.get(R.string.report_filled)).append(" ---\n");
        b.append("Where: ").append(step < 0 ? "the main screen" : "the guide, step " + number(step, p) + " of " + steps(p) + " (" + NAMES[step] + ")").append('\n');
        b.append("Version: ").append(version).append(p.store ? ", from Google Play" : ", not from Google Play").append('\n');
        b.append("Phone: ").append(model).append(", Android API ").append(p.sdk).append('\n');
        b.append("Languages: ").append(languages).append('\n');
        b.append("Done: agreed ").append(yes(p.agreed)).append(", microphone ").append(yes(p.mic)).append(", accessibility ").append(p.stuck ? "stuck" : yes(p.on)).append('\n');
        b.append("Dictations so far: ").append(dictated == 0 ? "none" : dictated == 1 ? "one" : dictated < 10 ? "a few" : dictated < 100 ? "tens" : "hundreds").append('\n');
        if (!crash.isEmpty()) b.append("\nThe last crash:\n").append(crash);
        return b.toString();
    }
    private static String yes(boolean v) { return v ? "yes" : "no"; }

    static int next(Phone p) {
        if (p.choose) return CHOOSE;   // first, so that it comes while the user does the rest
        if (!p.agreed) return WHY;
        if (!p.mic) return MIC;
        if (!p.on) return p.tried && p.blocks() && !p.stuck ? BLOCKED : ON;
        return TRY;
    }

    static boolean ready(Phone p) { return !p.choose && p.agreed && p.mic && p.on; }

    private static int steps(Phone p) { return p.apart ? 5 : 4; }
    /** Being blocked is part of turning it on. */
    private static int number(int step, Phone p) { return step == CHOOSE ? 1 : (step >= BLOCKED ? step : step + 1) + (p.apart ? 1 : 0); }
    /** "Step 2 of 4". */
    static String place(int step, Phone p) { return p.words.get(R.string.step_of, "" + number(step, p), "" + steps(p)); }

    static Page page(int step, Phone p) {
        Words w = p.words;
        String installed = w.get(R.string.ui_installed_apps);
        switch (step) {
            case CHOOSE:
                // GuideActivity writes on the button how much it is, by what is marked
                return new Page(CHOOSE, w.get(R.string.choose_title)).add(w.get(R.string.choose_how), "@languages").keys(w.get(R.string.download_yes), null);
            case WHY:
                // Google Play asks for this page: what the accessibility service reads and why, apart from any other
                // matter, before it is turned on, and with a button to agree and one to refuse.
                return new Page(WHY, w.get(R.string.why_title)).add("@guide_bubble", w.get(R.string.why_intro), w.get(R.string.why_reads),
                        w.get(R.string.why_keyboard), w.get(R.string.why_field), w.get(p.sdk >= 33 ? R.string.why_character : R.string.why_text),
                        w.get(R.string.why_does), w.get(R.string.why_not_kept)).keys(w.get(R.string.why_agree), w.get(R.string.why_refuse));
            case MIC:
                if (p.refused) return new Page(MIC, w.get(R.string.mic_allow)).add(w.get(R.string.mic_by_hand), w.get(R.string.do_press),
                        w.get(R.string.mic_enter, w.get(R.string.ui_permissions), w.get(R.string.ui_microphone)),
                        w.get(R.string.mic_choose, w.get(R.string.ui_only_while_using))).keys(w.get(R.string.open_app_info), null);
                return new Page(MIC, w.get(R.string.mic_allow)).add(w.get(R.string.mic_ask, w.get(R.string.ui_while_using)), "@guide_mic", w.get(R.string.mic_when))
                        .keys(w.get(R.string.mic_allow), null);
            case ON:
                if (p.stuck) return new Page(ON, w.get(R.string.stuck_title)).add(w.get(R.string.stuck_why), w.get(R.string.on_open, installed),
                        w.get(R.string.stuck_switch), "@guide_switch").keys(w.get(R.string.open_accessibility), null);
                Page on = new Page(ON, w.get(R.string.on_title));
                if (p.released) on.add(w.get(R.string.on_released));
                else if (p.blocks()) on.add(w.get(R.string.on_warning));
                on.add(w.get(R.string.on_open, installed) + (p.sdk >= 33 ? "" : " " + w.get(R.string.on_or, w.get(R.string.ui_downloaded_apps))), "@guide_list");
                // the three dots of the next page are there only after a tap that Android blocked, and a grey row does not invite one
                if (p.blocks() && !p.released) on.add(w.get(R.string.on_grey), "@guide_denied", w.get(R.string.on_grey_next, w.get(R.string.ui_allow)));
                else on.add(w.get(R.string.on_switch, w.get(R.string.ui_allow)), "@guide_switch");
                return on
                        .keys(w.get(R.string.open_accessibility), !p.blocks() ? null : w.get(p.released ? R.string.still_blocked : R.string.was_blocked));
            case BLOCKED:
                return new Page(BLOCKED, w.get(R.string.blocked_title)).add(w.get(R.string.blocked_message, w.get(R.string.blocked_retry)), "@guide_denied",
                        w.get(R.string.blocked_menu, w.get(R.string.ui_restricted)), "@guide_menu", w.get(R.string.blocked_confirm), w.get(R.string.blocked_no_dots))
                        .keys(w.get(R.string.open_app_info), w.get(R.string.blocked_retry));
            default:
                Page t = new Page(TRY, w.get(R.string.try_title));
                if (p.empty) t.add(w.get(R.string.no_language_how));
                return t.add(w.get(R.string.try_how), "@field", "@guide_bubble").keys(w.get(R.string.finish), null);
        }
    }
}

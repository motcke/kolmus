package dev.mordechai.kolmus;

import java.io.File;
import java.util.ArrayList;
import java.util.Collections;
import java.util.HashSet;
import java.util.List;
import java.util.Set;

/**
 * The language files that are not in the app, and are fetched when the user asks for one (Download.java). Each holds one
 * language or a few. A downloaded one is unpacked next to those of the app, as <file>.model. No Android here, only
 * the numbers of its texts, so it runs in a plain JVM test.
 */
final class Pack {
    /** The engine's own repository, at the commit that engine.sh builds: the files there never change. */
    static final String COMMIT = "c2e03f26442ab2e4b9e14c3919a85eede2f86d84";
    /** First our copy of them (.github/workflows/languages.yml), and when it does not answer, the engine's repository. */
    static final String[] FROM = {
        "https://github.com/motcke/kolmus/releases/download/languages-" + COMMIT.substring(0, 7) + "/",
        "https://raw.githubusercontent.com/dkaraush/tinyasr/" + COMMIT + "/models/",
    };

    /** Its name there, without .tzf.gz. */
    final String file;
    /** In bytes, as fetched and unpacked. */
    final long size, unpacked;
    /** Of the file as fetched. */
    final String sha256;
    final List<String> codes = new ArrayList<String>();
    private final List<Integer> names = new ArrayList<Integer>();
    private final List<String> brief = new ArrayList<String>();

    /** languages: for each one the engine's code, its name (R.string), and what the button by the bubble says. */
    Pack(String file, long size, long unpacked, String sha256, Object... languages) {
        this.file = file; this.size = size; this.unpacked = unpacked; this.sha256 = sha256;
        for (int i = 0; i < languages.length; i += 3) { codes.add((String) languages[i]); names.add((Integer) languages[i + 1]); brief.add((String) languages[i + 2]); }
    }

    // test/run.sh with PACKS checks all of it against the files. Left out: en-fa (fa is newer), the Bengali of gu-bn-...
    // (bn is newer), and the codes that only write the same language in another way (ar-EG, hi-Deva, ja-Hira).
    static final Pack[] ALL = {
        new Pack("am", 36730123, 41182851, "51a75b6df8bdc1b1d220015c5a9849499dfe63b8e1c59b7e9d4fa5777f6bb827",
                "am", R.string.lang_am, "AM"),
        new Pack("ar", 31288207, 47732701, "5fe1ead077de58c3ad899b9ca8f25bf64797872ca8f8a380d41a8ed927e8cbb4",
                "ar", R.string.lang_ar, "AR"),
        new Pack("be", 36771925, 41182431, "550c75a2e67f7d9a8f9a294a30d174ea3d4e6823035ce7905581f034c406f744",
                "be", R.string.lang_be, "BE"),
        new Pack("bg-sr-hr-bs-sl-mk", 36792926, 41178617, "633afa5ce0d5f8395bf340c40d74135e8c688e9039d7a29b2f3793ceb1fe55a9",
                "bg", R.string.lang_bg, "BG", "sr", R.string.lang_sr, "СР", "sr_latn", R.string.lang_sr_latn, "SR", "hr", R.string.lang_hr, "HR", "bs", R.string.lang_bs, "BS", "sl", R.string.lang_sl, "SL", "mk", R.string.lang_mk, "MK"),
        new Pack("bn", 35834382, 40115488, "acf676cdf33b97072f83224a5af7af105f1a4d86d7e448b6a4afc5d387cba791",
                "bn", R.string.lang_bn, "BN"),
        new Pack("el", 35845004, 40113843, "d3f8672c1908d2bcc34c92ee33b32ea89deea0c0e94559b923d5b4a7f3cc2361",
                "el", R.string.lang_el, "EL"),
        new Pack("en-es-it-pt", 32201841, 36923569, "7f2dcfcf16abd076769291aff538afa48ae08697c1ec69b90c7b9896f28b2e20",
                "es", R.string.lang_es, "ES", "it", R.string.lang_it, "IT", "pt", R.string.lang_pt, "PT"),
        new Pack("en-km", 30127841, 34618350, "3c967ecf85208ef859f8610084df306b844f01a82f072aeda1413f960774d590",
                "km", R.string.lang_km, "KM"),
        new Pack("fa", 35815700, 40114515, "aaec798b1752cac92070a21f76ade1eb5773d118990345006f92891978a81514",
                "fa", R.string.lang_fa, "FA"),
        new Pack("fr-de", 32274593, 37013290, "bad824503ae2250abab9004e36e863746e540209e01200a2294314e185a6b226",
                "fr", R.string.lang_fr, "FR", "de", R.string.lang_de, "DE"),
        new Pack("gu-bn-pa-si-or-as", 38290793, 42788832, "5199fb8981ed019731d7baa1b078043607814b9c10ee76f0ef741a4583d9c83d",
                "gu", R.string.lang_gu, "GU", "pa", R.string.lang_pa, "PA", "si", R.string.lang_si, "SI", "or", R.string.lang_or, "OR", "as", R.string.lang_as, "AS"),
        new Pack("hi-mr-ur", 31845599, 42916681, "5f537351717b1770462a9d5b5c073e02a8f861b7610afcf517f7b7127cff3840",
                "hi", R.string.lang_hi, "HI", "mr", R.string.lang_mr, "MR", "ur", R.string.lang_ur, "UR"),
        new Pack("hu-fi-et", 37774766, 42240304, "1a9748a89206e1dd0d34111d36e9c26e6ce81118da9258287601adcaaebca353",
                "hu", R.string.lang_hu, "HU", "fi", R.string.lang_fi, "FI", "et", R.string.lang_et, "ET"),
        new Pack("id-ms", 31307751, 37020915, "6182c427226c7ac59e92690fb86cde8414eba8ecb41af1d048bfb19d0e552756",
                "id", R.string.lang_id, "ID", "ms", R.string.lang_ms, "MS"),
        new Pack("ja", 38764152, 43302166, "a45ae9ceefd835f445129186d305162ee40a2c7603b2c8bd762e4a51cbb303d7",
                "ja", R.string.lang_ja, "JA"),
        new Pack("ka-hy", 36813389, 41183471, "28977ea8f4dae34968e1bc8f717dc8c34773fdbad97e5991c4fa369e22e5d73b",
                "ka", R.string.lang_ka, "KA", "hy", R.string.lang_hy, "HY"),
        new Pack("kk-ky", 37766871, 42249763, "8cebf29c2f128fbbeed46a93681f47303dc80d0418a723671ba56fe2c2da1f06",
                "kk", R.string.lang_kk, "KK", "ky", R.string.lang_ky, "KY"),
        new Pack("ko", 37771646, 42241406, "90628502ceb88b0d06f7d47a0d01f2a2c5be7ff5df940050c8a58837396a24f0",
                "ko", R.string.lang_ko, "KO"),
        new Pack("ku", 36787172, 41178347, "9036cad19914bbdef6e57e75632c397bfea8a38fa2c247ac07098deb73e4b04a",
                "ku-Kurmanji", R.string.lang_ku_kurmanji, "KU", "ku-Sorani", R.string.lang_ku_sorani, "KS"),
        new Pack("lt-lv", 36807639, 41175992, "908d833e27a77289c20ff114b9567e45836d33eb7b79af037df649906b7d6991",
                "lt", R.string.lang_lt, "LT", "lv", R.string.lang_lv, "LV"),
        new Pack("mn", 36715471, 41184009, "4ad0c074a4996f2e7de27a96504b5967fb53dc218b1c701c7c7b34d87f50f295",
                "mn", R.string.lang_mn, "MN"),
        new Pack("my", 35838550, 40117529, "d0deec7b8c745e5f66424c3b98e745d300b0c5f881372a040216dfcbdffda7ce",
                "my", R.string.lang_my, "MY"),
        new Pack("nl-sv-no-da-is-af", 38278216, 42774575, "f3953e13b986071c11fc333ae6d9ca973fc0a67e9364fb5203e4ac7082e8d234",
                "nl", R.string.lang_nl, "NL", "sv", R.string.lang_sv, "SV", "no-Bokmål", R.string.lang_no_bokmal, "NO", "no-Nynorsk", R.string.lang_no_nynorsk, "NN", "da", R.string.lang_da, "DA", "is", R.string.lang_is, "IS", "af", R.string.lang_af, "AF"),
        new Pack("pl-cs-sk", 31813790, 39697123, "571550b959e5214de3d8426db75cf108eda63bb532795200c32f0838fbb91849",
                "pl", R.string.lang_pl, "PL", "cs", R.string.lang_cs, "CS", "sk", R.string.lang_sk, "SK"),
        new Pack("ro-sq", 36809390, 41175750, "3ded1e7a2330cf38ebabbf1521d90f91ab6f3c32fbf01be009910fc190546d91",
                "ro", R.string.lang_ro, "RO", "sq", R.string.lang_sq, "SQ"),
        new Pack("ta-te-kn-ml", 38749394, 43324246, "650a602c38c3472f0edc7aed79419fa059dc1b8887dc2e49e2333503add04853",
                "ta", R.string.lang_ta, "TA", "te", R.string.lang_te, "TE", "kn", R.string.lang_kn, "KN", "ml", R.string.lang_ml, "ML"),
        new Pack("tg", 36742404, 41182427, "33eaf337b15c98673606e8865be06aa5847c329aed16fd623ac80cdf46592785",
                "tg", R.string.lang_tg, "TG"),
        new Pack("th-lo", 36804890, 41183271, "eb8454822468b5d6b84846cd51ad92b1714278d435cefb818f8b43de68916e5c",
                "th", R.string.lang_th, "TH", "lo", R.string.lang_lo, "LO"),
        new Pack("tk", 36778359, 41178490, "17c8a03f92f6a80f3d20536fea81b685b8fe801f7b2226c767cf0f27fb27c967",
                "tk", R.string.lang_tk, "TK"),
        new Pack("tr-az", 31313514, 37020527, "84120b4649fa4d0d44888ef149d03cac9e4cdfd895d3dd17739f07cc63c85f67",
                "tr", R.string.lang_tr, "TR", "az", R.string.lang_az, "AZ"),
        new Pack("tt-ba", 37754690, 42248672, "ef115fb5378a2dfed47504c39383fb64a57561fdc417044e1732a2959b7feb7c",
                "tt", R.string.lang_tt, "TT", "ba", R.string.lang_ba, "BA"),
        new Pack("uz", 34192850, 39151265, "525696fb30a35ca5adb5615faec55553f451b9c2aa5401b33fa15bec2ae833b6",
                "uz-Latn", R.string.lang_uz_latn, "UZ", "uz-Cyrl", R.string.lang_uz_cyrl, "ЎЗ"),
        new Pack("vi", 36794081, 41179177, "3181dd5e2382c447fb09e204b90dd43f5cf93d44dab32ee20bb2b162cee139bb",
                "vi", R.string.lang_vi, "VI"),
        new Pack("yue", 39728127, 44359429, "8e7cce5aed5c546930259bb7f0eb5073b72194c2a403775b5b30e00c32fec29e",
                "yue", R.string.lang_yue, "YUE"),
        new Pack("zh", 37248441, 49852403, "5c381dab6ed388ac485c957835e3fe0d67edaebf00c98163b0666dabab478eea",
                "zh-Hans", R.string.lang_zh_hans, "简", "zh-Hant", R.string.lang_zh_hant, "繁"),
    };

    /** The two that the app usually comes with. In the version for Google Play they are downloaded like the others (Inside.java). */
    static final Pack[] BASE = {
        new Pack("he", 37799563, 42249722, "dcda824d137c690816796803af6dfccaab82beb3a1d9387e446803b12aa2d365",
                "he", R.string.lang_he, "עב"),
        new Pack("en", 33400935, 38257705, "5215d4e6c90b9c119f1267862d83833ba5b6ea9c28c5df4ebefe4265e26f2f53",
                "en", R.string.lang_en, "EN", "ru", R.string.lang_ru, "RU", "uk", R.string.lang_uk, "UA"),
    };
    /** What can be downloaded in this version. */
    static List<Pack> all() {
        List<Pack> l = new ArrayList<Pack>();
        if (!Inside.LANGUAGES) Collections.addAll(l, BASE);
        Collections.addAll(l, ALL);
        return l;
    }

    /** The one a language is in, or null: it is in the app, or unknown. */
    static Pack of(String code) {
        for (Pack p : all()) if (p.codes.contains(code)) return p;
        return null;
    }
    /** How much there is to fetch for these, in bytes: languages may share a file. */
    static long size(Iterable<String> codes) {
        Set<Pack> l = new HashSet<Pack>();
        for (String c : codes) l.add(of(c));
        long all = 0;
        for (Pack p : l) if (p != null) all += p.size;
        return all;
    }
    int name(String code) { return names.get(codes.indexOf(code)); }
    String brief(String code) { return brief.get(codes.indexOf(code)); }
    /** The size as people say it, in megabytes. */
    static String mega(long bytes) { return "" + (bytes + 500000) / 1000000; }

    File model(File dir) { return new File(dir, file + ".model"); }
    /** What came so far. */
    File part(File dir) { return new File(dir, file + ".gz"); }
    /** Its place appears only when it is whole (Download.java). */
    boolean ready(File dir) { return model(dir).length() == unpacked; }

    /** Frees the room, once none of its languages is in use. */
    void delete(File dir, List<String> inUse) {
        for (String c : codes) if (inUse.contains(c)) return;
        model(dir).delete();
    }
}

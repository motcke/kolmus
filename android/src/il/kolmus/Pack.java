package il.kolmus;

import java.io.File;
import java.util.ArrayList;
import java.util.List;

/**
 * The language files that are not in the app, and are fetched when the user asks for one (Download.java). Each holds one
 * language or a few. A downloaded one is unpacked next to those of the app, as <file>.model. No Android here, so it runs
 * in a plain JVM test.
 */
final class Pack {
    /** The engine's own repository, at the commit that engine.sh builds: the files there never change. */
    static final String COMMIT = "c2e03f26442ab2e4b9e14c3919a85eede2f86d84";
    static final String FROM = "https://raw.githubusercontent.com/dkaraush/tinyasr/" + COMMIT + "/models/";

    /** Its name there, without .tzf.gz. */
    final String file;
    /** In bytes, as fetched and unpacked. */
    final long size, unpacked;
    /** Of the file as fetched. */
    final String sha256;
    final List<String> codes = new ArrayList<String>();
    private final List<String> names = new ArrayList<String>(), brief = new ArrayList<String>();

    /** languages: for each one the engine's code, its name, and what the button by the bubble says. */
    Pack(String file, long size, long unpacked, String sha256, String... languages) {
        this.file = file; this.size = size; this.unpacked = unpacked; this.sha256 = sha256;
        for (int i = 0; i < languages.length; i += 3) { codes.add(languages[i]); names.add(languages[i + 1]); brief.add(languages[i + 2]); }
    }

    // test/run.sh with PACKS checks all of it against the files. Left out: en-fa (fa is newer), the Bengali of gu-bn-...
    // (bn is newer), and the codes that only write the same language in another way (ar-EG, hi-Deva, ja-Hira).
    static final Pack[] ALL = {
        new Pack("am", 36730123, 41182851, "51a75b6df8bdc1b1d220015c5a9849499dfe63b8e1c59b7e9d4fa5777f6bb827",
                "am", "אמהרית", "AM"),
        new Pack("ar", 31288207, 47732701, "5fe1ead077de58c3ad899b9ca8f25bf64797872ca8f8a380d41a8ed927e8cbb4",
                "ar", "ערבית", "AR"),
        new Pack("be", 36771925, 41182431, "550c75a2e67f7d9a8f9a294a30d174ea3d4e6823035ce7905581f034c406f744",
                "be", "בלארוסית", "BE"),
        new Pack("bg-sr-hr-bs-sl-mk", 36792926, 41178617, "633afa5ce0d5f8395bf340c40d74135e8c688e9039d7a29b2f3793ceb1fe55a9",
                "bg", "בולגרית", "BG", "sr", "סרבית (קירילית)", "СР", "sr_latn", "סרבית (לטינית)", "SR", "hr", "קרואטית", "HR", "bs", "בוסנית", "BS", "sl", "סלובנית", "SL", "mk", "מקדונית", "MK"),
        new Pack("bn", 35834382, 40115488, "acf676cdf33b97072f83224a5af7af105f1a4d86d7e448b6a4afc5d387cba791",
                "bn", "בנגלית", "BN"),
        new Pack("el", 35845004, 40113843, "d3f8672c1908d2bcc34c92ee33b32ea89deea0c0e94559b923d5b4a7f3cc2361",
                "el", "יוונית", "EL"),
        new Pack("en-es-it-pt", 32201841, 36923569, "7f2dcfcf16abd076769291aff538afa48ae08697c1ec69b90c7b9896f28b2e20",
                "es", "ספרדית", "ES", "it", "איטלקית", "IT", "pt", "פורטוגלית", "PT"),
        new Pack("en-km", 30127841, 34618350, "3c967ecf85208ef859f8610084df306b844f01a82f072aeda1413f960774d590",
                "km", "קמרית", "KM"),
        new Pack("fa", 35815700, 40114515, "aaec798b1752cac92070a21f76ade1eb5773d118990345006f92891978a81514",
                "fa", "פרסית", "FA"),
        new Pack("fr-de", 32274593, 37013290, "bad824503ae2250abab9004e36e863746e540209e01200a2294314e185a6b226",
                "fr", "צרפתית", "FR", "de", "גרמנית", "DE"),
        new Pack("gu-bn-pa-si-or-as", 38290793, 42788832, "5199fb8981ed019731d7baa1b078043607814b9c10ee76f0ef741a4583d9c83d",
                "gu", "גוג׳ראטית", "GU", "pa", "פנג׳אבית", "PA", "si", "סינהלית", "SI", "or", "אודיה", "OR", "as", "אסאמית", "AS"),
        new Pack("hi-mr-ur", 31845599, 42916681, "5f537351717b1770462a9d5b5c073e02a8f861b7610afcf517f7b7127cff3840",
                "hi", "הינדי", "HI", "mr", "מראטהית", "MR", "ur", "אורדו", "UR"),
        new Pack("hu-fi-et", 37774766, 42240304, "1a9748a89206e1dd0d34111d36e9c26e6ce81118da9258287601adcaaebca353",
                "hu", "הונגרית", "HU", "fi", "פינית", "FI", "et", "אסטונית", "ET"),
        new Pack("id-ms", 31307751, 37020915, "6182c427226c7ac59e92690fb86cde8414eba8ecb41af1d048bfb19d0e552756",
                "id", "אינדונזית", "ID", "ms", "מלאית", "MS"),
        new Pack("ja", 38764152, 43302166, "a45ae9ceefd835f445129186d305162ee40a2c7603b2c8bd762e4a51cbb303d7",
                "ja", "יפנית", "JA"),
        new Pack("ka-hy", 36813389, 41183471, "28977ea8f4dae34968e1bc8f717dc8c34773fdbad97e5991c4fa369e22e5d73b",
                "ka", "גאורגית", "KA", "hy", "ארמנית", "HY"),
        new Pack("kk-ky", 37766871, 42249763, "8cebf29c2f128fbbeed46a93681f47303dc80d0418a723671ba56fe2c2da1f06",
                "kk", "קזחית", "KK", "ky", "קירגיזית", "KY"),
        new Pack("ko", 37771646, 42241406, "90628502ceb88b0d06f7d47a0d01f2a2c5be7ff5df940050c8a58837396a24f0",
                "ko", "קוריאנית", "KO"),
        new Pack("ku", 36787172, 41178347, "9036cad19914bbdef6e57e75632c397bfea8a38fa2c247ac07098deb73e4b04a",
                "ku-Kurmanji", "כורדית (קורמנג׳י)", "KU", "ku-Sorani", "כורדית (סוראני)", "KS"),
        new Pack("lt-lv", 36807639, 41175992, "908d833e27a77289c20ff114b9567e45836d33eb7b79af037df649906b7d6991",
                "lt", "ליטאית", "LT", "lv", "לטבית", "LV"),
        new Pack("mn", 36715471, 41184009, "4ad0c074a4996f2e7de27a96504b5967fb53dc218b1c701c7c7b34d87f50f295",
                "mn", "מונגולית", "MN"),
        new Pack("my", 35838550, 40117529, "d0deec7b8c745e5f66424c3b98e745d300b0c5f881372a040216dfcbdffda7ce",
                "my", "בורמזית", "MY"),
        new Pack("nl-sv-no-da-is-af", 38278216, 42774575, "f3953e13b986071c11fc333ae6d9ca973fc0a67e9364fb5203e4ac7082e8d234",
                "nl", "הולנדית", "NL", "sv", "שוודית", "SV", "no-Bokmål", "נורווגית (בוקמול)", "NO", "no-Nynorsk", "נורווגית (נינורסק)", "NN", "da", "דנית", "DA", "is", "איסלנדית", "IS", "af", "אפריקאנס", "AF"),
        new Pack("pl-cs-sk", 31813790, 39697123, "571550b959e5214de3d8426db75cf108eda63bb532795200c32f0838fbb91849",
                "pl", "פולנית", "PL", "cs", "צ׳כית", "CS", "sk", "סלובקית", "SK"),
        new Pack("ro-sq", 36809390, 41175750, "3ded1e7a2330cf38ebabbf1521d90f91ab6f3c32fbf01be009910fc190546d91",
                "ro", "רומנית", "RO", "sq", "אלבנית", "SQ"),
        new Pack("ta-te-kn-ml", 38749394, 43324246, "650a602c38c3472f0edc7aed79419fa059dc1b8887dc2e49e2333503add04853",
                "ta", "טמילית", "TA", "te", "טלוגו", "TE", "kn", "קנאדה", "KN", "ml", "מליאלאם", "ML"),
        new Pack("tg", 36742404, 41182427, "33eaf337b15c98673606e8865be06aa5847c329aed16fd623ac80cdf46592785",
                "tg", "טג׳יקית", "TG"),
        new Pack("th-lo", 36804890, 41183271, "eb8454822468b5d6b84846cd51ad92b1714278d435cefb818f8b43de68916e5c",
                "th", "תאית", "TH", "lo", "לאית", "LO"),
        new Pack("tk", 36778359, 41178490, "17c8a03f92f6a80f3d20536fea81b685b8fe801f7b2226c767cf0f27fb27c967",
                "tk", "טורקמנית", "TK"),
        new Pack("tr-az", 31313514, 37020527, "84120b4649fa4d0d44888ef149d03cac9e4cdfd895d3dd17739f07cc63c85f67",
                "tr", "טורקית", "TR", "az", "אזרית", "AZ"),
        new Pack("tt-ba", 37754690, 42248672, "ef115fb5378a2dfed47504c39383fb64a57561fdc417044e1732a2959b7feb7c",
                "tt", "טטרית", "TT", "ba", "בשקירית", "BA"),
        new Pack("uz", 34192850, 39151265, "525696fb30a35ca5adb5615faec55553f451b9c2aa5401b33fa15bec2ae833b6",
                "uz-Latn", "אוזבקית (לטינית)", "UZ", "uz-Cyrl", "אוזבקית (קירילית)", "ЎЗ"),
        new Pack("vi", 36794081, 41179177, "3181dd5e2382c447fb09e204b90dd43f5cf93d44dab32ee20bb2b162cee139bb",
                "vi", "וייטנאמית", "VI"),
        new Pack("yue", 39728127, 44359429, "8e7cce5aed5c546930259bb7f0eb5073b72194c2a403775b5b30e00c32fec29e",
                "yue", "קנטונזית", "YUE"),
        new Pack("zh", 37248441, 49852403, "5c381dab6ed388ac485c957835e3fe0d67edaebf00c98163b0666dabab478eea",
                "zh-Hans", "סינית (מפושטת)", "简", "zh-Hant", "סינית (מסורתית)", "繁"),
    };

    /** The one a language is in, or null: it is in the app, or unknown. */
    static Pack of(String code) {
        for (Pack p : ALL) if (p.codes.contains(code)) return p;
        return null;
    }
    String name(String code) { return names.get(codes.indexOf(code)); }
    String brief(String code) { return brief.get(codes.indexOf(code)); }
    /** The size as people say it. */
    static String mega(long bytes) { return (bytes + 500000) / 1000000 + " מ״ב"; }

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

//! The language files that are not in the app, and are fetched when the user asks for one (download.rs). Each holds one
//! language or a few. The same list as in android/src/dev/mordechai/kolmus/Pack.java.

use crate::prefs;
use std::path::PathBuf;

/// At the commit of the engine that engine.sh fetches, so the files never change. First our copy of them
/// (.github/workflows/languages.yml), and when it does not answer, the engine's repository.
pub const FROM: [&str; 2] = [
    "https://github.com/motcke/kolmus/releases/download/languages-c2e03f2/",
    "https://raw.githubusercontent.com/dkaraush/tinyasr/c2e03f26442ab2e4b9e14c3919a85eede2f86d84/models/",
];

pub struct Pack {
    /// Its name there, without .tzf.gz.
    pub file: &'static str,
    /// In bytes, as fetched and kept.
    pub size: u64,
    pub sha256: &'static str,
    /// The engine's code of each, and the key of its name (ui.rs).
    pub languages: &'static [(&'static str, &'static str)],
}

// left out: en-fa (fa is newer), the Bengali of gu-bn-... (bn is newer), and the codes that only write the same language
// in another way (ar-EG, hi-Deva, ja-Hira)
#[rustfmt::skip]
pub static ALL: &[Pack] = &[
    Pack { file: "am", size: 36730123, sha256: "51a75b6df8bdc1b1d220015c5a9849499dfe63b8e1c59b7e9d4fa5777f6bb827", languages: &[("am", "language.am")] },
    Pack { file: "ar", size: 31288207, sha256: "5fe1ead077de58c3ad899b9ca8f25bf64797872ca8f8a380d41a8ed927e8cbb4", languages: &[("ar", "language.ar")] },
    Pack { file: "be", size: 36771925, sha256: "550c75a2e67f7d9a8f9a294a30d174ea3d4e6823035ce7905581f034c406f744", languages: &[("be", "language.be")] },
    Pack { file: "bg-sr-hr-bs-sl-mk", size: 36792926, sha256: "633afa5ce0d5f8395bf340c40d74135e8c688e9039d7a29b2f3793ceb1fe55a9", languages: &[("bg", "language.bg"), ("sr", "language.sr"), ("sr_latn", "language.sr_latn"), ("hr", "language.hr"), ("bs", "language.bs"), ("sl", "language.sl"), ("mk", "language.mk")] },
    Pack { file: "bn", size: 35834382, sha256: "acf676cdf33b97072f83224a5af7af105f1a4d86d7e448b6a4afc5d387cba791", languages: &[("bn", "language.bn")] },
    Pack { file: "el", size: 35845004, sha256: "d3f8672c1908d2bcc34c92ee33b32ea89deea0c0e94559b923d5b4a7f3cc2361", languages: &[("el", "language.el")] },
    Pack { file: "en-es-it-pt", size: 32201841, sha256: "7f2dcfcf16abd076769291aff538afa48ae08697c1ec69b90c7b9896f28b2e20", languages: &[("es", "language.es"), ("it", "language.it"), ("pt", "language.pt")] },
    Pack { file: "en-km", size: 30127841, sha256: "3c967ecf85208ef859f8610084df306b844f01a82f072aeda1413f960774d590", languages: &[("km", "language.km")] },
    Pack { file: "fa", size: 35815700, sha256: "aaec798b1752cac92070a21f76ade1eb5773d118990345006f92891978a81514", languages: &[("fa", "language.fa")] },
    Pack { file: "fr-de", size: 32274593, sha256: "bad824503ae2250abab9004e36e863746e540209e01200a2294314e185a6b226", languages: &[("fr", "language.fr"), ("de", "language.de")] },
    Pack { file: "gu-bn-pa-si-or-as", size: 38290793, sha256: "5199fb8981ed019731d7baa1b078043607814b9c10ee76f0ef741a4583d9c83d", languages: &[("gu", "language.gu"), ("pa", "language.pa"), ("si", "language.si"), ("or", "language.or"), ("as", "language.as")] },
    Pack { file: "hi-mr-ur", size: 31845599, sha256: "5f537351717b1770462a9d5b5c073e02a8f861b7610afcf517f7b7127cff3840", languages: &[("hi", "language.hi"), ("mr", "language.mr"), ("ur", "language.ur")] },
    Pack { file: "hu-fi-et", size: 37774766, sha256: "1a9748a89206e1dd0d34111d36e9c26e6ce81118da9258287601adcaaebca353", languages: &[("hu", "language.hu"), ("fi", "language.fi"), ("et", "language.et")] },
    Pack { file: "id-ms", size: 31307751, sha256: "6182c427226c7ac59e92690fb86cde8414eba8ecb41af1d048bfb19d0e552756", languages: &[("id", "language.id"), ("ms", "language.ms")] },
    Pack { file: "ja", size: 38764152, sha256: "a45ae9ceefd835f445129186d305162ee40a2c7603b2c8bd762e4a51cbb303d7", languages: &[("ja", "language.ja")] },
    Pack { file: "ka-hy", size: 36813389, sha256: "28977ea8f4dae34968e1bc8f717dc8c34773fdbad97e5991c4fa369e22e5d73b", languages: &[("ka", "language.ka"), ("hy", "language.hy")] },
    Pack { file: "kk-ky", size: 37766871, sha256: "8cebf29c2f128fbbeed46a93681f47303dc80d0418a723671ba56fe2c2da1f06", languages: &[("kk", "language.kk"), ("ky", "language.ky")] },
    Pack { file: "ko", size: 37771646, sha256: "90628502ceb88b0d06f7d47a0d01f2a2c5be7ff5df940050c8a58837396a24f0", languages: &[("ko", "language.ko")] },
    Pack { file: "ku", size: 36787172, sha256: "9036cad19914bbdef6e57e75632c397bfea8a38fa2c247ac07098deb73e4b04a", languages: &[("ku-Kurmanji", "language.ku_kurmanji"), ("ku-Sorani", "language.ku_sorani")] },
    Pack { file: "lt-lv", size: 36807639, sha256: "908d833e27a77289c20ff114b9567e45836d33eb7b79af037df649906b7d6991", languages: &[("lt", "language.lt"), ("lv", "language.lv")] },
    Pack { file: "mn", size: 36715471, sha256: "4ad0c074a4996f2e7de27a96504b5967fb53dc218b1c701c7c7b34d87f50f295", languages: &[("mn", "language.mn")] },
    Pack { file: "my", size: 35838550, sha256: "d0deec7b8c745e5f66424c3b98e745d300b0c5f881372a040216dfcbdffda7ce", languages: &[("my", "language.my")] },
    Pack { file: "nl-sv-no-da-is-af", size: 38278216, sha256: "f3953e13b986071c11fc333ae6d9ca973fc0a67e9364fb5203e4ac7082e8d234", languages: &[("nl", "language.nl"), ("sv", "language.sv"), ("no-Bokmål", "language.no_bokmal"), ("no-Nynorsk", "language.no_nynorsk"), ("da", "language.da"), ("is", "language.is"), ("af", "language.af")] },
    Pack { file: "pl-cs-sk", size: 31813790, sha256: "571550b959e5214de3d8426db75cf108eda63bb532795200c32f0838fbb91849", languages: &[("pl", "language.pl"), ("cs", "language.cs"), ("sk", "language.sk")] },
    Pack { file: "ro-sq", size: 36809390, sha256: "3ded1e7a2330cf38ebabbf1521d90f91ab6f3c32fbf01be009910fc190546d91", languages: &[("ro", "language.ro"), ("sq", "language.sq")] },
    Pack { file: "ta-te-kn-ml", size: 38749394, sha256: "650a602c38c3472f0edc7aed79419fa059dc1b8887dc2e49e2333503add04853", languages: &[("ta", "language.ta"), ("te", "language.te"), ("kn", "language.kn"), ("ml", "language.ml")] },
    Pack { file: "tg", size: 36742404, sha256: "33eaf337b15c98673606e8865be06aa5847c329aed16fd623ac80cdf46592785", languages: &[("tg", "language.tg")] },
    Pack { file: "th-lo", size: 36804890, sha256: "eb8454822468b5d6b84846cd51ad92b1714278d435cefb818f8b43de68916e5c", languages: &[("th", "language.th"), ("lo", "language.lo")] },
    Pack { file: "tk", size: 36778359, sha256: "17c8a03f92f6a80f3d20536fea81b685b8fe801f7b2226c767cf0f27fb27c967", languages: &[("tk", "language.tk")] },
    Pack { file: "tr-az", size: 31313514, sha256: "84120b4649fa4d0d44888ef149d03cac9e4cdfd895d3dd17739f07cc63c85f67", languages: &[("tr", "language.tr"), ("az", "language.az")] },
    Pack { file: "tt-ba", size: 37754690, sha256: "ef115fb5378a2dfed47504c39383fb64a57561fdc417044e1732a2959b7feb7c", languages: &[("tt", "language.tt"), ("ba", "language.ba")] },
    Pack { file: "uz", size: 34192850, sha256: "525696fb30a35ca5adb5615faec55553f451b9c2aa5401b33fa15bec2ae833b6", languages: &[("uz-Latn", "language.uz_latn"), ("uz-Cyrl", "language.uz_cyrl")] },
    Pack { file: "vi", size: 36794081, sha256: "3181dd5e2382c447fb09e204b90dd43f5cf93d44dab32ee20bb2b162cee139bb", languages: &[("vi", "language.vi")] },
    Pack { file: "yue", size: 39728127, sha256: "8e7cce5aed5c546930259bb7f0eb5073b72194c2a403775b5b30e00c32fec29e", languages: &[("yue", "language.yue")] },
    Pack { file: "zh", size: 37248441, sha256: "5c381dab6ed388ac485c957835e3fe0d67edaebf00c98163b0666dabab478eea", languages: &[("zh-Hans", "language.zh_hans"), ("zh-Hant", "language.zh_hant")] },
];

/// The one a language is in. None: it is in the app, or unknown.
pub fn of(code: &str) -> Option<&'static Pack> {
    ALL.iter().find(|p| p.languages.iter().any(|l| l.0 == code))
}

/// The code of each language there is, and the key of its name.
pub fn languages() -> impl Iterator<Item = &'static (&'static str, &'static str)> {
    ALL.iter().flat_map(|p| p.languages)
}

pub fn folder() -> PathBuf {
    prefs::folder().join("languages")
}

impl Pack {
    pub fn name(&self) -> String {
        format!("{}.tzf.gz", self.file)
    }
    pub fn path(&self) -> PathBuf {
        folder().join(self.name())
    }
    /// What came so far.
    pub fn part(&self) -> PathBuf {
        folder().join(format!("{}.part", self.file))
    }
    /// It gets its name only when it is whole, and was checked.
    pub fn ready(&self) -> bool {
        self.path().metadata().is_ok_and(|m| m.len() == self.size)
    }
    pub fn came(&self) -> u64 {
        self.part().metadata().map_or(0, |m| m.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn list() {
        let codes: HashSet<_> = languages().map(|l| l.0).chain(crate::lang::ALL).collect();
        let names: HashSet<_> = languages().map(|l| l.1).collect();
        assert_eq!((codes.len(), names.len()), (languages().count() + 4, languages().count()), "each once");
        assert!(ALL.iter().all(|p| p.sha256.len() == 64 && (25_000_000..45_000_000).contains(&p.size)));
        assert!(of("it").unwrap().file == "en-es-it-pt" && of("he").is_none() && of("en").is_none() && of("").is_none());
    }
}

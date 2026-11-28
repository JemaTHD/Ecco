//! The few texts shown by the backend itself (tray menu, taskbar buttons,
//! error messages). The interface language is chosen in the webview, which
//! tells us with `set_language`; the installer's choice is read from
//! `lang.txt` next to the exe.

use std::path::PathBuf;
use std::sync::RwLock;

pub const LANGS: [&str; 10] = ["en", "zh", "hi", "es", "ar", "fr", "bn", "pt", "ru", "ur"];

static LANG: RwLock<&'static str> = RwLock::new("fr");

pub fn set(lang: &str) -> bool {
    match LANGS.iter().find(|l| **l == lang) {
        Some(l) => {
            if let Ok(mut cur) = LANG.write() {
                *cur = l;
            }
            true
        }
        None => false,
    }
}

pub fn current() -> &'static str {
    LANG.read().map(|l| *l).unwrap_or("fr")
}

/// Language picked in the installer, if any.
pub fn installer_choice() -> Option<String> {
    let path: PathBuf = std::env::current_exe().ok()?.parent()?.join("lang.txt");
    let s = std::fs::read_to_string(path).ok()?;
    let s = s.trim().to_lowercase();
    LANGS.contains(&s.as_str()).then_some(s)
}

/// Text for `key` in the current language, with `{x}` placeholders filled from `args`.
pub fn t(key: &str, args: &[(&str, &str)]) -> String {
    let mut s = text(current(), key).or_else(|| text("fr", key)).unwrap_or(key).to_string();
    for (k, v) in args {
        s = s.replace(&format!("{{{k}}}"), v);
    }
    s
}

fn text(lang: &str, key: &str) -> Option<&'static str> {
    let i = LANGS.iter().position(|l| *l == lang)?;
    TEXTS.iter().find(|(k, _)| *k == key).map(|(_, v)| v[i])
}

// Columns follow LANGS: en, zh, hi, es, ar, fr, bn, pt, ru, ur.
const TEXTS: &[(&str, [&str; 10])] = &[
    ("play", ["Play", "播放", "चलाएँ", "Reproducir", "تشغيل", "Lecture", "চালান", "Reproduzir", "Воспроизвести", "چلائیں"]),
    ("pause", ["Pause", "暂停", "रोकें", "Pausa", "إيقاف مؤقت", "Pause", "বিরতি", "Pausa", "Пауза", "روکیں"]),
    ("next", ["Next", "下一首", "अगला", "Siguiente", "التالي", "Suivant", "পরবর্তী", "Seguinte", "Следующий", "اگلا"]),
    ("prev", ["Previous", "上一首", "पिछला", "Anterior", "السابق", "Précédent", "পূর্ববর্তী", "Anterior", "Предыдущий", "پچھلا"]),
    ("open", ["Open Ecco", "打开 Ecco", "Ecco खोलें", "Abrir Ecco", "فتح Ecco", "Ouvrir Ecco", "Ecco খুলুন", "Abrir o Ecco", "Открыть Ecco", "Ecco کھولیں"]),
    ("quit", ["Quit", "退出", "बंद करें", "Salir", "إنهاء", "Quitter", "বন্ধ করুন", "Sair", "Выйти", "بند کریں"]),
    ("cover_unreadable", ["Unreadable cover", "无法读取封面", "कवर पढ़ा नहीं जा सका", "No se puede leer la portada", "تعذّرت قراءة الغلاف", "Pochette illisible", "কভার পড়া যায়নি", "Não foi possível ler a capa", "Не удалось прочитать обложку", "کور پڑھا نہیں جا سکا"]),
    ("image_unreadable", ["Unreadable image: {e}", "无法读取图片：{e}", "छवि पढ़ी नहीं जा सकी: {e}", "No se puede leer la imagen: {e}", "تعذّرت قراءة الصورة: {e}", "Image illisible : {e}", "ছবি পড়া যায়নি: {e}", "Não foi possível ler a imagem: {e}", "Не удалось прочитать изображение: {e}", "تصویر پڑھی نہیں جا سکی: {e}"]),
    ("track_not_found", ["Track not found", "找不到该曲目", "ट्रैक नहीं मिला", "Canción no encontrada", "لم يُعثر على المقطع", "Morceau introuvable", "ট্র্যাক পাওয়া যায়নি", "Faixa não encontrada", "Трек не найден", "ٹریک نہیں ملا"]),
    ("lrc_file", [".lrc file", ".lrc 文件", ".lrc फ़ाइल", "archivo .lrc", "ملف ‎.lrc", "fichier .lrc", ".lrc ফাইল", "ficheiro .lrc", "файл .lrc", "‎.lrc فائل"]),
    ("file_tags", ["file tags", "文件标签", "फ़ाइल टैग", "etiquetas del archivo", "وسوم الملف", "tags du fichier", "ফাইলের ট্যাগ", "etiquetas do ficheiro", "теги файла", "فائل کے ٹیگز"]),
    ("lrclib_down", ["Can't reach LRCLIB: {e}", "无法连接 LRCLIB：{e}", "LRCLIB से संपर्क नहीं हो सका: {e}", "No se puede conectar con LRCLIB: {e}", "تعذّر الاتصال بـ LRCLIB: {e}", "LRCLIB injoignable : {e}", "LRCLIB-এ পৌঁছানো যায়নি: {e}", "Não foi possível contactar o LRCLIB: {e}", "LRCLIB недоступен: {e}", "LRCLIB سے رابطہ نہیں ہو سکا: {e}"]),
    ("mb_status", ["MusicBrainz replied {code}", "MusicBrainz 返回 {code}", "MusicBrainz ने {code} लौटाया", "MusicBrainz respondió {code}", "ردّ MusicBrainz بالرمز {code}", "MusicBrainz a répondu {code}", "MusicBrainz {code} উত্তর দিয়েছে", "O MusicBrainz respondeu {code}", "MusicBrainz ответил {code}", "MusicBrainz نے {code} جواب دیا"]),
    ("mb_down", ["Can't reach MusicBrainz: {e}", "无法连接 MusicBrainz：{e}", "MusicBrainz से संपर्क नहीं हो सका: {e}", "No se puede conectar con MusicBrainz: {e}", "تعذّر الاتصال بـ MusicBrainz: {e}", "MusicBrainz injoignable : {e}", "MusicBrainz-এ পৌঁছানো যায়নি: {e}", "Não foi possível contactar o MusicBrainz: {e}", "MusicBrainz недоступен: {e}", "MusicBrainz سے رابطہ نہیں ہو سکا: {e}"]),
    ("mb_busy", ["MusicBrainz is busy, try again in a moment", "MusicBrainz 繁忙，请稍后再试", "MusicBrainz व्यस्त है, थोड़ी देर में फिर कोशिश करें", "MusicBrainz está saturado, inténtalo de nuevo en un momento", "MusicBrainz مشغول، حاول مرة أخرى بعد قليل", "MusicBrainz est surchargé, réessaie dans un instant", "MusicBrainz ব্যস্ত, একটু পরে আবার চেষ্টা করুন", "O MusicBrainz está sobrecarregado, tenta novamente daqui a pouco", "MusicBrainz перегружен, попробуйте чуть позже", "MusicBrainz مصروف ہے، تھوڑی دیر بعد دوبارہ کوشش کریں"]),
    ("no_cover", ["No cover available for this album", "此专辑没有可用封面", "इस एल्बम के लिए कोई कवर उपलब्ध नहीं", "No hay portada disponible para este álbum", "لا يتوفر غلاف لهذا الألبوم", "Pas de pochette disponible pour cet album", "এই অ্যালবামের কোনো কভার নেই", "Não há capa disponível para este álbum", "Для этого альбома нет обложки", "اس البم کا کوئی کور دستیاب نہیں"]),
    ("no_output", ["No audio output available", "没有可用的音频输出", "कोई ऑडियो आउटपुट उपलब्ध नहीं", "No hay ninguna salida de audio disponible", "لا يوجد مخرج صوت متاح", "Aucune sortie audio disponible", "কোনো অডিও আউটপুট নেই", "Nenhuma saída de áudio disponível", "Нет доступного аудиовыхода", "کوئی آڈیو آؤٹ پٹ دستیاب نہیں"]),
    ("cant_play", ["Can't play: {e}", "无法播放：{e}", "चलाया नहीं जा सका: {e}", "No se puede reproducir: {e}", "تعذّر التشغيل: {e}", "Lecture impossible : {e}", "চালানো যায়নি: {e}", "Não foi possível reproduzir: {e}", "Не удаётся воспроизвести: {e}", "چلایا نہیں جا سکا: {e}"]),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_text_is_filled() {
        for (k, v) in TEXTS {
            assert!(v.iter().all(|s| !s.is_empty()), "{k}");
        }
        assert_eq!(t("mb_status", &[("code", "503")]), "MusicBrainz a répondu 503");
    }
}

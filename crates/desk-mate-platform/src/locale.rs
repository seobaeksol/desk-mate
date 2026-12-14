use desk_mate_core::Locale;
use windows_sys::Win32::Globalization::GetUserDefaultUILanguage;

/// Returns `Locale::Ko` for Korean Windows UI languages, otherwise `Locale::En`.
pub fn detect_system_locale() -> Locale {
    let lang_id = unsafe { GetUserDefaultUILanguage() };
    // Primary language ID for Korean (LANG_KOREAN) is 0x12.
    if (lang_id & 0x3FF) == 0x12 {
        Locale::Ko
    } else {
        Locale::En
    }
}

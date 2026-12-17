use std::env;
use std::fs;
use std::path::PathBuf;

fn main() {
    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let target_env = env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    if target_os != "windows" || target_env != "msvc" {
        return;
    }

    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let ico_path = manifest_dir.join("assets").join("app_icon.ico");
    println!("cargo:rerun-if-changed={}", ico_path.display());
    println!("cargo:rerun-if-env-changed=CARGO_PKG_VERSION");

    let mut res = Vec::new();
    // 32-byte empty Win32 .res header
    res.extend_from_slice(&[
        0, 0, 0, 0, // DataSize = 0
        0x20, 0, 0, 0, // HeaderSize = 32
        0xFF, 0xFF, 0, 0, // Type = 0
        0xFF, 0xFF, 0, 0, // Name = 0
        0, 0, 0, 0, // DataVersion
        0, 0, // MemoryFlags
        0, 0, // LanguageId
        0, 0, 0, 0, // Version
        0, 0, 0, 0, // Characteristics
    ]);

    if let Ok(ico) = fs::read(&ico_path) {
        if ico.len() >= 6 {
            let count = u16::from_le_bytes([ico[4], ico[5]]) as usize;
            if count > 0 && ico.len() >= 6 + count * 16 {
                let mut grp = Vec::new();
                grp.extend_from_slice(&ico[0..6]); // GRPICONDIR: reserved(2), type(2), count(2)
                let mut valid = true;

                for i in 0..count {
                    let entry_off = 6 + i * 16;
                    let entry = &ico[entry_off..entry_off + 16];
                    let bytes_in_res =
                        u32::from_le_bytes([entry[8], entry[9], entry[10], entry[11]]) as usize;
                    let img_offset =
                        u32::from_le_bytes([entry[12], entry[13], entry[14], entry[15]]) as usize;
                    if img_offset + bytes_in_res > ico.len() {
                        valid = false;
                        break;
                    }
                    let icon_id = (i + 1) as u16;
                    // RT_ICON = 3
                    write_res_entry(
                        &mut res,
                        3,
                        icon_id,
                        &ico[img_offset..img_offset + bytes_in_res],
                    );

                    // GRPICONDIRENTRY (14 bytes = first 12 bytes of ICONDIRENTRY + u16 nID)
                    grp.extend_from_slice(&entry[0..12]);
                    grp.extend_from_slice(&icon_id.to_le_bytes());
                }

                if valid {
                    // RT_GROUP_ICON = 14, Name = 1
                    write_res_entry(&mut res, 14, 1, &grp);
                }
            }
        }
    }

    // RT_VERSION = 16, Name = 1
    let pkg_ver = env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "1.0.0".to_string());
    let ver_bytes = build_version_info(&pkg_ver);
    write_res_entry(&mut res, 16, 1, &ver_bytes);

    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let res_path = out_dir.join("app_icon.res");
    fs::write(&res_path, &res).expect("write app_icon.res");
    println!("cargo:rustc-link-arg-bins={}", res_path.display());
    println!(
        "cargo:rustc-link-arg-bins=/MANIFESTDEPENDENCY:type='win32' name='Microsoft.Windows.Common-Controls' version='6.0.0.0' processorArchitecture='*' publicKeyToken='6595b64144ccf1df' language='*'"
    );
}

fn parse_version_parts(ver: &str) -> (u16, u16, u16, u16) {
    let clean = ver.split('-').next().unwrap_or(ver);
    let mut parts = clean.split('.').map(|s| s.parse::<u16>().unwrap_or(0));
    let major = parts.next().unwrap_or(1);
    let minor = parts.next().unwrap_or(0);
    let patch = parts.next().unwrap_or(0);
    (major, minor, patch, 0)
}

fn pad4(buf: &mut Vec<u8>) {
    while buf.len() % 4 != 0 {
        buf.push(0);
    }
}

fn push_utf16_nul(buf: &mut Vec<u8>, s: &str) -> u16 {
    let mut count: u16 = 0;
    for u in s.encode_utf16() {
        buf.extend_from_slice(&u.to_le_bytes());
        count += 1;
    }
    buf.extend_from_slice(&0u16.to_le_bytes());
    count + 1
}

fn patch_len(buf: &mut [u8], start: usize) {
    let len = (buf.len() - start) as u16;
    buf[start..start + 2].copy_from_slice(&len.to_le_bytes());
}

fn write_version_string(buf: &mut Vec<u8>, key: &str, val: &str) {
    pad4(buf);
    let start = buf.len();
    buf.extend_from_slice(&0u16.to_le_bytes()); // wLength placeholder
    let val_len_pos = buf.len();
    buf.extend_from_slice(&0u16.to_le_bytes()); // wValueLength placeholder (in UTF-16 code units)
    buf.extend_from_slice(&1u16.to_le_bytes()); // wType = 1 (text)
    push_utf16_nul(buf, key);
    pad4(buf);
    let val_units = push_utf16_nul(buf, val);
    buf[val_len_pos..val_len_pos + 2].copy_from_slice(&val_units.to_le_bytes());
    patch_len(buf, start);
}

fn build_version_info(pkg_ver: &str) -> Vec<u8> {
    let (maj, min, pat, rev) = parse_version_parts(pkg_ver);
    let file_ver_ms = ((maj as u32) << 16) | (min as u32);
    let file_ver_ls = ((pat as u32) << 16) | (rev as u32);
    let file_ver_str = format!("{maj}.{min}.{pat}.{rev}");

    let mut buf = Vec::new();
    let root_start = buf.len();
    buf.extend_from_slice(&0u16.to_le_bytes()); // wLength
    buf.extend_from_slice(&52u16.to_le_bytes()); // wValueLength = sizeof(VS_FIXEDFILEINFO)
    buf.extend_from_slice(&0u16.to_le_bytes()); // wType = 0 (binary)
    push_utf16_nul(&mut buf, "VS_VERSION_INFO");
    pad4(&mut buf);

    // VS_FIXEDFILEINFO (52 bytes)
    buf.extend_from_slice(&0xFEEF04BDu32.to_le_bytes()); // dwSignature
    buf.extend_from_slice(&0x00010000u32.to_le_bytes()); // dwStrucVersion
    buf.extend_from_slice(&file_ver_ms.to_le_bytes()); // dwFileVersionMS
    buf.extend_from_slice(&file_ver_ls.to_le_bytes()); // dwFileVersionLS
    buf.extend_from_slice(&file_ver_ms.to_le_bytes()); // dwProductVersionMS
    buf.extend_from_slice(&file_ver_ls.to_le_bytes()); // dwProductVersionLS
    buf.extend_from_slice(&0x3Fu32.to_le_bytes()); // dwFileFlagsMask
    buf.extend_from_slice(&0u32.to_le_bytes()); // dwFileFlags
    buf.extend_from_slice(&0x00040004u32.to_le_bytes()); // dwFileOS = VOS_NT_WINDOWS32
    buf.extend_from_slice(&1u32.to_le_bytes()); // dwFileType = VFT_APP
    buf.extend_from_slice(&0u32.to_le_bytes()); // dwFileSubtype
    buf.extend_from_slice(&0u32.to_le_bytes()); // dwFileDateMS
    buf.extend_from_slice(&0u32.to_le_bytes()); // dwFileDateLS

    // StringFileInfo
    pad4(&mut buf);
    let sfi_start = buf.len();
    buf.extend_from_slice(&0u16.to_le_bytes());
    buf.extend_from_slice(&0u16.to_le_bytes());
    buf.extend_from_slice(&1u16.to_le_bytes());
    push_utf16_nul(&mut buf, "StringFileInfo");

    // StringTable (040904B0 = US English, Unicode)
    pad4(&mut buf);
    let st_start = buf.len();
    buf.extend_from_slice(&0u16.to_le_bytes());
    buf.extend_from_slice(&0u16.to_le_bytes());
    buf.extend_from_slice(&1u16.to_le_bytes());
    push_utf16_nul(&mut buf, "040904B0");

    let entries = [
        ("CompanyName", "seobaeksol"),
        ("FileDescription", "Desk Mate - Desktop Typing Companion"),
        ("FileVersion", file_ver_str.as_str()),
        ("InternalName", "desk-mate.exe"),
        ("LegalCopyright", "Copyright (c) seobaeksol (MIT License)"),
        ("OriginalFilename", "desk-mate.exe"),
        ("ProductName", "Desk Mate"),
        ("ProductVersion", pkg_ver),
        (
            "Comments",
            "https://github.com/seobaeksol/desk-mate | seobaeksol@gmail.com",
        ),
    ];
    for (k, v) in entries {
        write_version_string(&mut buf, k, v);
    }
    patch_len(&mut buf, st_start);
    patch_len(&mut buf, sfi_start);

    // VarFileInfo
    pad4(&mut buf);
    let vfi_start = buf.len();
    buf.extend_from_slice(&0u16.to_le_bytes());
    buf.extend_from_slice(&0u16.to_le_bytes());
    buf.extend_from_slice(&1u16.to_le_bytes());
    push_utf16_nul(&mut buf, "VarFileInfo");

    // Var: Translation
    pad4(&mut buf);
    let var_start = buf.len();
    buf.extend_from_slice(&0u16.to_le_bytes());
    buf.extend_from_slice(&4u16.to_le_bytes()); // wValueLength = 4 bytes
    buf.extend_from_slice(&0u16.to_le_bytes()); // wType = 0 (binary)
    push_utf16_nul(&mut buf, "Translation");
    pad4(&mut buf);
    buf.extend_from_slice(&0x0409u16.to_le_bytes()); // English (US)
    buf.extend_from_slice(&0x04B0u16.to_le_bytes()); // Unicode
    patch_len(&mut buf, var_start);
    patch_len(&mut buf, vfi_start);

    patch_len(&mut buf, root_start);
    buf
}

fn write_res_entry(out: &mut Vec<u8>, type_id: u16, name_id: u16, data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_le_bytes()); // DataSize
    out.extend_from_slice(&32u32.to_le_bytes()); // HeaderSize
    out.extend_from_slice(&0xFFFFu16.to_le_bytes());
    out.extend_from_slice(&type_id.to_le_bytes());
    out.extend_from_slice(&0xFFFFu16.to_le_bytes());
    out.extend_from_slice(&name_id.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes()); // DataVersion
    out.extend_from_slice(&0x1030u16.to_le_bytes()); // MemoryFlags (MOVEABLE | PURE | DISCARDABLE)
    out.extend_from_slice(&0x0409u16.to_le_bytes()); // LanguageId (en-US)
    out.extend_from_slice(&0u32.to_le_bytes()); // Version
    out.extend_from_slice(&0u32.to_le_bytes()); // Characteristics
    out.extend_from_slice(data);
    while out.len() % 4 != 0 {
        out.push(0);
    }
}

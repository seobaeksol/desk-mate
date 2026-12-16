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

    let Ok(ico) = fs::read(&ico_path) else {
        return;
    };
    if ico.len() < 6 {
        return;
    }

    let count = u16::from_le_bytes([ico[4], ico[5]]) as usize;
    if count == 0 || ico.len() < 6 + count * 16 {
        return;
    }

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

    let mut grp = Vec::new();
    grp.extend_from_slice(&ico[0..6]); // GRPICONDIR: reserved(2), type(2), count(2)

    for i in 0..count {
        let entry_off = 6 + i * 16;
        let entry = &ico[entry_off..entry_off + 16];
        let bytes_in_res = u32::from_le_bytes([entry[8], entry[9], entry[10], entry[11]]) as usize;
        let img_offset = u32::from_le_bytes([entry[12], entry[13], entry[14], entry[15]]) as usize;
        if img_offset + bytes_in_res > ico.len() {
            return;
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

    // RT_GROUP_ICON = 14, Name = 1
    write_res_entry(&mut res, 14, 1, &grp);

    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let res_path = out_dir.join("app_icon.res");
    fs::write(&res_path, &res).expect("write app_icon.res");
    println!("cargo:rustc-link-arg-bins={}", res_path.display());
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

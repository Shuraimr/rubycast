//! Clean environment for the programs rubycast starts (adb, scrcpy, pactl).
//!
//! Why: the AppImage launcher points `LD_LIBRARY_PATH`, `GTK_*`, `GIO_*`, `GST_*` … at the libraries bundled inside
//! the AppImage. Child processes inherit these, so the system's scrcpy loads the AppImage's copies instead of its own
//! and dies before printing anything ("libcom_err.so.2: cannot open shared object file"). Outside an AppImage
//! (`APPDIR` unset: deb, rpm, `cargo tauri dev`) nothing is removed.
//!
//! rubycast'ın başlattığı programlar (adb, scrcpy, pactl) için temiz ortam.
//!
//! Neden: AppImage başlatıcısı `LD_LIBRARY_PATH`, `GTK_*`, `GIO_*`, `GST_*` … değişkenlerini AppImage'ın içindeki
//! kütüphanelere yöneltir. Alt süreçler bunları devralır; sistemdeki scrcpy kendi kütüphaneleri yerine AppImage'dakileri
//! yükler ve hiçbir şey yazamadan çöker ("libcom_err.so.2: cannot open shared object file"). AppImage dışında
//! (`APPDIR` yok: deb, rpm, `cargo tauri dev`) hiçbir şey silinmez.

use std::ffi::OsStr;

/// Variables the AppImage launcher sets for its own bundled libraries.
/// AppImage başlatıcısının kendi kütüphaneleri için koyduğu değişkenler.
const APPIMAGE_DEGISKENLERI: &[&str] = &[
    "LD_LIBRARY_PATH",
    "LD_PRELOAD",
    "GDK_PIXBUF_MODULE_FILE",
    "GDK_PIXBUF_MODULEDIR",
    "GIO_MODULE_DIR",
    "GSETTINGS_SCHEMA_DIR",
    "GST_PLUGIN_SYSTEM_PATH",
    "GST_PLUGIN_SYSTEM_PATH_1_0",
    "GST_PLUGIN_SCANNER",
    "GTK_PATH",
    "GTK_DATA_PREFIX",
    "GTK_EXE_PREFIX",
    "GTK_IM_MODULE_FILE",
    "PYTHONHOME",
    "PYTHONPATH",
    "PERLLIB",
    "QT_PLUGIN_PATH",
];

/// Names to remove from a child's environment: all of the above inside an AppImage, none otherwise.
/// Alt sürecin ortamından silinecek adlar: AppImage içindeysek yukarıdakilerin hepsi, değilsek hiçbiri.
fn silinecekler() -> &'static [&'static str] {
    if std::env::var_os("APPDIR").is_some() { APPIMAGE_DEGISKENLERI } else { &[] }
}

/// `tokio::process::Command::new` with the AppImage variables removed.
/// AppImage değişkenleri silinmiş `tokio::process::Command::new`.
pub fn komut(program: impl AsRef<OsStr>) -> tokio::process::Command {
    let mut k = tokio::process::Command::new(program);
    for ad in silinecekler() {
        k.env_remove(ad);
    }
    k
}

/// Same as [`komut`] for the blocking `std::process::Command` (used in `Drop`, where async isn't possible).
/// [`komut`]'un engelleyen `std::process::Command` karşılığı (`Drop` içinde kullanılır; orada async olmaz).
pub fn komut_std(program: impl AsRef<OsStr>) -> std::process::Command {
    let mut k = std::process::Command::new(program);
    for ad in silinecekler() {
        k.env_remove(ad);
    }
    k
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn kutuphane_yolu_listede() {
        assert!(APPIMAGE_DEGISKENLERI.contains(&"LD_LIBRARY_PATH"));
    }
}

//! Pages from a scanner, through Windows. None of this needs the engine.

use std::{
    fs,
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

use windows::{
    Devices::{
        Enumeration::{DeviceClass, DeviceInformation},
        Scanners::{ImageScanner, ImageScannerFormat, ImageScannerScanSource},
    },
    Storage::StorageFolder,
    core::HSTRING,
};

use crate::{contract::EngineError, image};

/// One scanned page.
pub struct Page {
    pub(crate) bytes: Vec<u8>,
    pub(crate) extension: &'static str,
}

/// Scans with the first scanner, with its own default settings.
pub fn pages() -> Result<Vec<Page>, EngineError> {
    let time = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_nanos());
    let scratch = std::env::temp_dir().join(format!("rnotes-scan-{time}"));
    fs::create_dir(&scratch).map_err(crate::folder::io_error)?;
    let pages = scan_into(&scratch);
    // Left behind, the pages would stay outside the notes folder for good.
    let _ = fs::remove_dir_all(&scratch);
    pages
}

fn refused(message: impl Into<String>) -> EngineError {
    EngineError::Other {
        message: message.into(),
    }
}

fn scan_into(scratch: &Path) -> Result<Vec<Page>, EngineError> {
    let failed = |error: windows::core::Error| {
        refused(format!("The scan did not work. {}", error.message()))
    };
    let devices = DeviceInformation::FindAllAsyncDeviceClass(DeviceClass::ImageScanner)
        .and_then(|search| search.join())
        .map_err(failed)?;
    if devices.Size().map_err(failed)? == 0 {
        return Err(refused("No scanner is connected."));
    }
    let files = (|| {
        let id = devices.GetAt(0)?.Id()?;
        let scanner = ImageScanner::FromIdAsync(&id)?.join()?;
        // Either format can be shown in a note; a scanner may offer a bitmap.
        let source = if scanner.IsScanSourceSupported(ImageScannerScanSource::Flatbed)? {
            let settings = scanner.FlatbedConfiguration()?;
            if settings.IsFormatSupported(ImageScannerFormat::Jpeg)? {
                settings.SetFormat(ImageScannerFormat::Jpeg)?;
            } else {
                settings.SetFormat(ImageScannerFormat::Png)?;
            }
            ImageScannerScanSource::Flatbed
        } else {
            let settings = scanner.FeederConfiguration()?;
            if settings.IsFormatSupported(ImageScannerFormat::Jpeg)? {
                settings.SetFormat(ImageScannerFormat::Jpeg)?;
            } else {
                settings.SetFormat(ImageScannerFormat::Png)?;
            }
            ImageScannerScanSource::Feeder
        };
        let folder =
            StorageFolder::GetFolderFromPathAsync(&HSTRING::from(scratch.as_os_str()))?.join()?;
        let result = scanner.ScanFilesToFolderAsync(source, &folder)?.join()?;
        let mut files = Vec::new();
        for file in result.ScannedFiles()? {
            files.push(file.Path()?.to_os_string());
        }
        Ok(files)
    })()
    .map_err(failed)?;
    files
        .into_iter()
        .map(|file| {
            let bytes = fs::read(file).map_err(crate::folder::io_error)?;
            let (_, extension) = image::kind(&bytes)
                .ok_or_else(|| refused("The scanner gave a picture RNotes cannot show."))?;
            Ok(Page { bytes, extension })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    #[test]
    #[ignore = "needs a scanner"]
    fn scans_a_page() {
        let pages = super::pages().unwrap_or_else(|error| panic!("{error:?}"));
        assert!(!pages.is_empty());
    }
}

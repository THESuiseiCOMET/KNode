use std::path::PathBuf;
use tauri::AppHandle;

pub fn pick_parent(app: &AppHandle, english: bool) -> Result<Option<PathBuf>, String> {
    let title = if english {
        "Choose where to save the project"
    } else {
        "选择项目保存位置"
    };

    #[cfg(windows)]
    {
        use tauri::Manager;
        let owner = app
            .get_webview_window("main")
            .ok_or("KNode window is unavailable")?
            .hwnd()
            .map_err(|e| e.to_string())?;
        let label = if english {
            "Create Project"
        } else {
            "创建项目"
        };
        windows::pick_folder(owner, title, label).map_err(|e| e.to_string())
    }

    #[cfg(not(windows))]
    {
        use tauri_plugin_dialog::DialogExt;
        app.dialog()
            .file()
            .set_title(title)
            .blocking_pick_folder()
            .map(|folder| folder.into_path().map_err(|e| e.to_string()))
            .transpose()
    }
}

#[cfg(windows)]
mod windows {
    use ::windows::{
        core::{Result, HSTRING},
        Win32::{
            Foundation::{ERROR_CANCELLED, HWND},
            System::Com::{
                CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize,
                CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE,
            },
            UI::Shell::{
                FileOpenDialog, IFileOpenDialog, FOS_FORCEFILESYSTEM, FOS_PICKFOLDERS,
                SIGDN_FILESYSPATH,
            },
        },
    };
    use std::{ffi::OsString, os::windows::ffi::OsStringExt, path::PathBuf};

    struct ComApartment;

    impl Drop for ComApartment {
        fn drop(&mut self) {
            // Balance successful initialization on this dialog thread.
            unsafe { CoUninitialize() }
        }
    }

    pub(super) fn pick_folder(owner: HWND, title: &str, label: &str) -> Result<Option<PathBuf>> {
        // The dialog and its COM interfaces stay on the calling blocking thread.
        unsafe {
            CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE).ok()?;
            let _apartment = ComApartment;
            let dialog: IFileOpenDialog =
                CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)?;
            dialog.SetOptions(dialog.GetOptions()? | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM)?;
            dialog.SetTitle(&HSTRING::from(title))?;
            dialog.SetOkButtonLabel(&HSTRING::from(label))?;

            match dialog.Show(Some(owner)) {
                Err(error) if error.code() == ERROR_CANCELLED.to_hresult() => return Ok(None),
                result => result?,
            }

            let display_name = dialog.GetResult()?.GetDisplayName(SIGDN_FILESYSPATH)?;
            let path = PathBuf::from(OsString::from_wide(display_name.as_wide()));
            CoTaskMemFree(Some(display_name.0.cast()));
            Ok(Some(path))
        }
    }
}

use tauri::AppHandle;

#[cfg(windows)]
mod platform {
    use std::ffi::c_void;
    use std::iter::once;
    use std::os::windows::ffi::OsStrExt;
    use std::path::Path;
    use std::sync::OnceLock;

    use windows::core::{implement, BOOL, HRESULT, PCWSTR};
    use windows::Win32::Foundation::{
        DRAGDROP_S_CANCEL, DRAGDROP_S_DROP, DRAGDROP_S_USEDEFAULTCURSORS, RPC_E_CHANGED_MODE, S_OK,
    };
    use windows::Win32::System::Com::{CoTaskMemFree, IDataObject};
    use windows::Win32::System::Ole::{
        DoDragDrop, IDropSource, IDropSource_Impl, OleInitialize, DROPEFFECT, DROPEFFECT_COPY,
        DROPEFFECT_MOVE,
    };
    use windows::Win32::System::SystemServices::{MK_LBUTTON, MODIFIERKEYS_FLAGS};
    use windows::Win32::UI::Shell::Common::ITEMIDLIST;
    use windows::Win32::UI::Shell::{
        BHID_DataObject, ILCreateFromPathW, IShellItemArray, SHCreateShellItemArrayFromIDLists,
    };

    #[implement(IDropSource)]
    struct DropSource;

    #[allow(non_snake_case)]
    impl IDropSource_Impl for DropSource_Impl {
        fn QueryContinueDrag(&self, escape: BOOL, keys: MODIFIERKEYS_FLAGS) -> HRESULT {
            if escape.as_bool() {
                DRAGDROP_S_CANCEL
            } else if !keys.contains(MK_LBUTTON) {
                DRAGDROP_S_DROP
            } else {
                S_OK
            }
        }

        fn GiveFeedback(&self, _effect: DROPEFFECT) -> HRESULT {
            DRAGDROP_S_USEDEFAULTCURSORS
        }
    }

    static OLE: OnceLock<std::result::Result<(), String>> = OnceLock::new();

    fn init_ole() -> std::result::Result<(), String> {
        OLE.get_or_init(|| unsafe {
            if let Err(error) = OleInitialize(None) {
                if error.code() != RPC_E_CHANGED_MODE {
                    return Err(error.message().to_string());
                }
            }
            Ok(())
        })
        .clone()
    }

    fn file_data_object(
        paths: &[String],
        pidls: &mut Vec<*const ITEMIDLIST>,
    ) -> std::result::Result<IDataObject, String> {
        unsafe {
            for path in paths {
                let wide: Vec<u16> = Path::new(path)
                    .as_os_str()
                    .encode_wide()
                    .chain(once(0))
                    .collect();
                pidls.push(ILCreateFromPathW(PCWSTR(wide.as_ptr())) as *const ITEMIDLIST);
            }

            if pidls.iter().any(|pidl| pidl.is_null()) {
                return Err("Could not resolve the dragged paths".into());
            }

            let array: IShellItemArray =
                SHCreateShellItemArrayFromIDLists(pidls).map_err(|e| e.to_string())?;
            array
                .BindToHandler(None, &BHID_DataObject)
                .map_err(|e| e.to_string())
        }
    }

    fn free_pidls(pidls: &[*const ITEMIDLIST]) {
        for pidl in pidls {
            if !pidl.is_null() {
                unsafe { CoTaskMemFree(Some(*pidl as *const c_void)) };
            }
        }
    }

    pub fn run(paths: &[String], move_items: bool) -> std::result::Result<(), String> {
        init_ole()?;
        let mut pidls = Vec::new();
        let result = match file_data_object(paths, &mut pidls) {
            Ok(object) => {
                let source: IDropSource = DropSource.into();
                let effects = if move_items {
                    DROPEFFECT_MOVE | DROPEFFECT_COPY
                } else {
                    DROPEFFECT_COPY
                };
                let mut applied = DROPEFFECT(0);
                unsafe {
                    DoDragDrop(&object, &source, effects, &mut applied)
                        .ok()
                        .map_err(|e| e.to_string())
                }
            }
            Err(error) => Err(error),
        };
        free_pidls(&pidls);
        result
    }
}

#[tauri::command]
pub async fn start_drag_out(
    app: AppHandle,
    paths: Vec<String>,
    mode: String,
) -> std::result::Result<(), String> {
    if paths.is_empty() {
        return Ok(());
    }
    #[cfg(windows)]
    {
        let move_items = mode == "move";
        let (sender, receiver) = std::sync::mpsc::channel();
        app.run_on_main_thread(move || {
            let _ = sender.send(platform::run(&paths, move_items));
        })
        .map_err(|error| error.to_string())?;
        receiver.recv().map_err(|error| error.to_string())?
    }
    #[cfg(not(windows))]
    {
        let _ = (app, paths, mode);
        Err("Dragging files out is only supported on Windows".into())
    }
}

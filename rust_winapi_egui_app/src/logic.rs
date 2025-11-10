use crate::app::MyApp;
use std::thread;
use windows_sys::Win32::Foundation::{GetLastError, HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleA;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExA, DefWindowProcA, DispatchMessageA, GetMessageA, PostQuitMessage,
    RegisterClassA, TranslateMessage, CS_HREDRAW, CS_VREDRAW, MSG, WNDCLASSA,
    WS_OVERLAPPEDWINDOW, WS_VISIBLE,
};

pub fn update(app: &mut MyApp, _ctx: &egui::Context, _frame: &mut eframe::Frame) {
    if app.open_new_window_requested {
        app.open_new_window_requested = false;
        spawn_winapi_window();
    }
}

pub fn handle_click_me_button(app: &mut MyApp) {
    app.text = "Button clicked!".to_string();
}

fn spawn_winapi_window() {
    thread::spawn(|| unsafe {
        let class_name = "MyWindowClass\0".as_ptr();
        let h_instance = GetModuleHandleA(std::ptr::null());

        let mut wnd_class: WNDCLASSA = std::mem::zeroed();
        wnd_class.style = CS_HREDRAW | CS_VREDRAW;
        wnd_class.lpfnWndProc = Some(wnd_proc);
        wnd_class.hInstance = h_instance;
        wnd_class.lpszClassName = class_name;


        if RegisterClassA(&wnd_class) == 0 {
            let error = GetLastError();
            panic!("Could not register class, error: {}", error);
        }

        let hwnd = CreateWindowExA(
            0,
            class_name,
            "My New WinAPI Window\0".as_ptr(),
            WS_OVERLAPPEDWINDOW | WS_VISIBLE,
            100,
            100,
            500,
            500,
            0,
            0,
            h_instance,
            std::ptr::null_mut(),
        );

        if hwnd == 0 {
            let error = GetLastError();
            panic!("Could not create window, error: {}", error);
        }

        let mut msg: MSG = std::mem::zeroed();
        while GetMessageA(&mut msg, 0, 0, 0) != 0 {
            TranslateMessage(&msg);
            DispatchMessageA(&msg);
        }
    });
}

unsafe extern "system" fn wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        windows_sys::Win32::UI::WindowsAndMessaging::WM_DESTROY => {
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcA(hwnd, msg, wparam, lparam),
    }
}

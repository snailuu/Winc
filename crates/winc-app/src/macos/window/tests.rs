//! `window` 的测试：`mouseDownCanMoveWindow` 的签名与 `NSView` 的声明一致，添加到子类后只
//! 生效一次且返回 `NO`。

use super::*;
use crate::macos::tests::method_encoding;

#[test]
fn title_bar_drags_reach_the_app() {
    // 添加的方法与 `NSView` 中的声明签名一致。
    assert_eq!(
        method_encoding(c"NSView", sel!(mouseDownCanMoveWindow), true),
        can_move_window_types().to_str().unwrap()
    );

    // 添加到新的 `NSView` 子类上：子类自身没有该方法（只继承了父类的实现），因此第一次
    // 添加成功；重复添加不做任何事。
    let class = objc2::runtime::ClassBuilder::new(c"WincTitleBarTestView", class!(NSView))
        .unwrap()
        .register();
    assert!(add_cannot_move_window(class));
    assert!(!add_cannot_move_window(class));
    let method = class.instance_method(sel!(mouseDownCanMoveWindow)).unwrap();
    // SAFETY: 方法是上面添加的 `cannot_move_window`，其签名与 `CanMoveWindow` 一致。
    let imp: CanMoveWindow = unsafe { std::mem::transmute(method.implementation()) };
    assert_eq!(
        imp(std::ptr::null_mut(), sel!(mouseDownCanMoveWindow)),
        Bool::NO
    );
}

#[test]
fn app_appearance_tracks_forced_theme() {
    let read_name = || -> Option<String> {
        // SAFETY: 在测试中查询 `NSApplication.sharedApplication.appearance.name` 均为只读公开属性。
        unsafe {
            let app: *mut AnyObject = msg_send![class!(NSApplication), sharedApplication];
            let app = app.as_ref()?;
            let appearance: *mut AnyObject = msg_send![app, appearance];
            let name: *mut AnyObject = msg_send![appearance.as_ref()?, name];
            rust_string(name.as_ref()?)
        }
    };

    // SAFETY: 测试结束后按之前的状态恢复 `NSApplication.appearance`。
    let original: Option<Retained<AnyObject>> = unsafe {
        let app: *mut AnyObject = msg_send![class!(NSApplication), sharedApplication];
        app.as_ref()
            .and_then(|app| Retained::retain(msg_send![app, appearance]))
    };

    set_app_appearance(Some(winit::window::Theme::Dark));
    assert_eq!(read_name().as_deref(), Some("NSAppearanceNameDarkAqua"));

    set_app_appearance(Some(winit::window::Theme::Light));
    assert_eq!(read_name().as_deref(), Some("NSAppearanceNameAqua"));

    set_app_appearance(None);
    assert_eq!(read_name(), None);

    // SAFETY: 恢复测试前的 `NSApplication.appearance`。
    unsafe {
        let app: *mut AnyObject = msg_send![class!(NSApplication), sharedApplication];
        if let Some(app) = app.as_ref() {
            let ptr = original
                .as_ref()
                .map_or(std::ptr::null_mut(), |a| Retained::as_ptr(a).cast_mut());
            let () = msg_send![app, setAppearance: ptr];
        }
    }
}

#[test]
fn tabbing_preference_rules() {
    // Manual (0): 无论是否全屏都不自动并入标签页。
    assert!(!should_tab_for_preference(0, false));
    assert!(!should_tab_for_preference(0, true));
    // Always (1): 窗口模式与全屏下都并入标签页。
    assert!(should_tab_for_preference(1, false));
    assert!(should_tab_for_preference(1, true));
    // InFullScreen (2): 仅在全屏下自动并入标签页。
    assert!(!should_tab_for_preference(2, false));
    assert!(should_tab_for_preference(2, true));
}

#[test]
fn full_size_content_view_rules() {
    assert!(needs_full_size_content_view(false, false));
    assert!(!needs_full_size_content_view(false, true));
    assert!(!needs_full_size_content_view(true, false));
    assert!(!needs_full_size_content_view(true, true));
}

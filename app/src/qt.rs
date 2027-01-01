//! The few Qt and KDE calls that cxx-qt-lib doesn't wrap.

use cxx_qt::casting::Upcast;
use cxx_qt_lib::QQmlApplicationEngine;
use std::pin::Pin;

#[cxx::bridge]
mod ffi {
    #[namespace = "QtWebEngineQuick"]
    unsafe extern "C++" {
        include!("QtWebEngineQuick/qtwebenginequickglobal.h");
        fn initialize();
    }

    unsafe extern "C++" {
        include!("cxx-qt-lib/qqmlengine.h");
        type QQmlEngine = cxx_qt_lib::QQmlEngine;
    }

    #[namespace = "KLocalization"]
    unsafe extern "C++" {
        include!("klocalizedqmlcontext.h");
        #[namespace = ""]
        type KLocalizedQmlContext;
        #[cxx_name = "setupLocalizedContext"]
        unsafe fn setup_localized_context(engine: *mut QQmlEngine) -> *mut KLocalizedQmlContext;
    }
}

/// Prepares the web engine. Must run before the application object is created.
pub fn initialize() {
    ffi::initialize();
}

/// Provides the i18n functions that KDE's own QML components call.
pub fn set_up_translations(engine: Pin<&mut QQmlApplicationEngine>) {
    let engine: Pin<&mut ffi::QQmlEngine> = engine.upcast_pin();
    // SAFETY: the pointer is valid, and the engine takes ownership of the context.
    unsafe { ffi::setup_localized_context(engine.get_unchecked_mut()) };
}

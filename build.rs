use cxx_qt_build::{CxxQtBuilder, QmlModule};

fn main() {
    CxxQtBuilder::new_qml_module(QmlModule::new("org.openoverlay").qml_file("qml/Main.qml"))
        // Quick draws the overlay; DBus is only used by the portal shim.
        .qt_module("Quick")
        .qt_module("DBus")
        .files(["src/overlay.rs", "src/portal.rs"])
        .cpp_files(["src/shim/portal.h", "src/shim/portal.cpp"])
        .build();
}

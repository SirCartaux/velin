set(VELIN_C_ABI_INCLUDE_DIR "${PROJECT_SOURCE_DIR}/crates/velin-ui-bridge/include")

add_library(velin_qt_bridge STATIC
    src/Batch.cpp
    src/Batch.h
    src/Film.cpp
    src/Film.h
    src/Extensions.cpp
    src/Share.h
    src/Extensions.h
    src/Listen.cpp
    src/Listen.h
    src/Pack.cpp
    src/Pack.h
    src/VelinBridge.cpp
    src/VelinBridge.h
    src/Tongue.cpp
    src/Works.cpp
    src/Works.h
    src/Halo.cpp
    src/Lead.cpp
    src/Sketch.cpp
    src/Sketch.h
    src/Motion.cpp
    src/Motion.h
    src/Plate.cpp
    src/Plate.h
    src/ScorePage.cpp
    src/Stage.cpp
    src/ScorePage.h
    src/PianoOutput.cpp
    src/PianoOutput.h
    src/Instruments.h
    src/MidiInput.h
)
target_compile_features(velin_qt_bridge PUBLIC cxx_std_20)
target_include_directories(velin_qt_bridge
    PUBLIC
        "${CMAKE_CURRENT_SOURCE_DIR}/src"
        "${VELIN_C_ABI_INCLUDE_DIR}"
)
target_link_libraries(velin_qt_bridge
    PUBLIC Qt6::Core
    PRIVATE Qt6::Quick Qt6::Qml Qt6::Svg "${VELIN_RUST_BRIDGE_LIBRARY}"
)
velin_enable_warnings(velin_qt_bridge)
add_dependencies(velin_qt_bridge velin_rust_ui_bridge_build)
set_target_properties(velin_qt_bridge PROPERTIES AUTOMOC ON)
# Die Wortliste liegt beim Programm und bei den Tests.
qt_add_resources(velin_qt_bridge "velin_tongues"
    PREFIX "/sprachen"
    BASE "${CMAKE_CURRENT_SOURCE_DIR}/qml"
    FILES "${CMAKE_CURRENT_SOURCE_DIR}/qml/english.tsv"
)

qt_add_executable(velin_desktop
    src/main.cpp
)
qt_add_resources(velin_desktop "velin_desktop_fonts"
    PREFIX "/fonts"
    BASE "${PROJECT_SOURCE_DIR}/resources/fonts"
    FILES
        "${PROJECT_SOURCE_DIR}/resources/fonts/Inter-Variable.ttf"
        "${PROJECT_SOURCE_DIR}/resources/fonts/SourceSerif4-Variable.ttf"
        "${PROJECT_SOURCE_DIR}/resources/fonts/Bravura.otf"
        "${PROJECT_SOURCE_DIR}/resources/fonts/OFL-Inter.txt"
        "${PROJECT_SOURCE_DIR}/resources/fonts/OFL-SourceSerif4.txt"
        "${PROJECT_SOURCE_DIR}/resources/fonts/OFL-Bravura.txt"
)
qt_add_qml_module(velin_desktop
    URI Velin.Desktop
    VERSION 1.0
    QML_FILES
        qml/Main.qml
        qml/Acts.js
        qml/Signs.js
        qml/Braille.js
    NO_CACHEGEN
    NO_GENERATE_QMLDIR
    NO_GENERATE_EXTRA_QMLDIRS
)
target_link_libraries(velin_desktop
    PRIVATE
        Qt6::Core
        Qt6::Gui
        Qt6::Qml
        Qt6::Quick
        velin_qt_bridge
)
velin_enable_warnings(velin_desktop)
set_target_properties(velin_desktop PROPERTIES
    OUTPUT_NAME "Vélin"
)
if(APPLE)
    set(VELIN_ICON "${PROJECT_SOURCE_DIR}/resources/icon/velin.icns")
    target_sources(velin_desktop PRIVATE "${VELIN_ICON}")
    set_source_files_properties("${VELIN_ICON}" PROPERTIES MACOSX_PACKAGE_LOCATION Resources)
    set_target_properties(velin_desktop PROPERTIES
        MACOSX_BUNDLE TRUE
        MACOSX_BUNDLE_BUNDLE_NAME "Vélin"
        MACOSX_BUNDLE_ICON_FILE "velin"
        MACOSX_BUNDLE_GUI_IDENTIFIER "org.velin.desktop"
        MACOSX_BUNDLE_SHORT_VERSION_STRING "${PROJECT_VERSION}"
        MACOSX_BUNDLE_BUNDLE_VERSION "${PROJECT_VERSION}"
    )
endif()
if(APPLE)
    target_sources(velin_qt_bridge PRIVATE src/Film.mm src/Listen.mm src/Instruments.mm src/MidiInput.mm src/Printer.mm src/Share.mm src/Top.mm src/Touch.mm)
    set_source_files_properties(src/Film.mm src/Listen.mm src/Instruments.mm src/MidiInput.mm src/Printer.mm src/Share.mm src/Top.mm src/Touch.mm PROPERTIES COMPILE_OPTIONS "-fobjc-arc")
else()
    target_sources(velin_qt_bridge PRIVATE src/FilmNone.cpp src/ListenNone.cpp src/InstrumentsNone.cpp src/MidiInputNone.cpp src/PrinterNone.cpp src/ShareNone.cpp src/TopNone.cpp src/TouchNone.cpp)
endif()
if(APPLE)
    target_link_libraries(velin_qt_bridge PRIVATE "-framework AudioToolbox"
        "-framework AppKit" "-framework PDFKit" "-framework CoreAudioKit"
        "-framework CoreAudio" "-framework CoreMIDI" "-framework AVFoundation"
        "-framework CoreMedia" "-framework CoreVideo" "-framework VideoToolbox")
endif()

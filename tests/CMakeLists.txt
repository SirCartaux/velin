add_executable(velin_qt_integration_test
    qt_bridge_integration_test.cpp
)
target_compile_features(velin_qt_integration_test PRIVATE cxx_std_20)
if(APPLE)
    target_sources(velin_qt_integration_test PRIVATE film_reader.mm)
    set_source_files_properties(film_reader.mm PROPERTIES COMPILE_OPTIONS "-fobjc-arc")
    target_link_libraries(velin_qt_integration_test PRIVATE "-framework CoreMIDI"
                          "-framework CoreGraphics")
endif()
target_link_libraries(velin_qt_integration_test
    PRIVATE
        Qt6::Core
        Qt6::Gui
        Qt6::Qml
        Qt6::Quick
        Qt6::QuickTest
        Qt6::Test
        velin_qt_bridge
)
velin_enable_warnings(velin_qt_integration_test)
set_target_properties(velin_qt_integration_test PROPERTIES AUTOMOC ON)

add_test(
    NAME velin.qt.integration
    COMMAND $<TARGET_FILE:velin_qt_integration_test>
)
set_tests_properties(velin.qt.integration PROPERTIES
    ENVIRONMENT "QT_QPA_PLATFORM=offscreen"
)

add_test(
    NAME velin.desktop.smoke
    COMMAND $<TARGET_FILE:velin_desktop> --smoke-test
)
set_tests_properties(velin.desktop.smoke PROPERTIES
    ENVIRONMENT "QT_QPA_PLATFORM=offscreen"
)

add_test(
    NAME velin.fonts.manifest
    COMMAND ${Python3_EXECUTABLE} "${CMAKE_SOURCE_DIR}/scripts/validate-fonts.py"
)
set_tests_properties(velin.fonts.manifest PROPERTIES
    WORKING_DIRECTORY "${CMAKE_SOURCE_DIR}"
)

add_test(
    NAME velin.requirements.register
    COMMAND ${Python3_EXECUTABLE} "${CMAKE_SOURCE_DIR}/scripts/validate-requirements.py"
)
set_tests_properties(velin.requirements.register PROPERTIES
    WORKING_DIRECTORY "${CMAKE_SOURCE_DIR}"
)

add_test(
    NAME velin.rust.workspace
    COMMAND
        ${CMAKE_COMMAND} -E env
        "CARGO_TARGET_DIR=${VELIN_CARGO_TARGET_DIR}"
        "${VELIN_CARGO_EXECUTABLE}" test --workspace --locked
)
set_tests_properties(velin.rust.workspace PROPERTIES
    WORKING_DIRECTORY "${CMAKE_SOURCE_DIR}"
    RESOURCE_LOCK "velin-cargo"
)

add_test(
    NAME velin.fixtures.p03
    COMMAND
        ${CMAKE_COMMAND} -E env
        "CARGO_TARGET_DIR=${VELIN_CARGO_TARGET_DIR}"
        "${VELIN_CARGO_EXECUTABLE}" run --locked --package velin-testkit
        --bin velin-fixturegen --
        --profile all
        --out "${CMAKE_BINARY_DIR}/fixtures/generated"
        --summary "${CMAKE_BINARY_DIR}/fixtures/P03_MANIFEST.tsv"
)
set_tests_properties(velin.fixtures.p03 PROPERTIES
    WORKING_DIRECTORY "${CMAKE_SOURCE_DIR}"
    RESOURCE_LOCK "velin-cargo"
)

# Recreate the data even when only the reference comparison is selected.
set_tests_properties(velin.fixtures.p03 PROPERTIES FIXTURES_SETUP p03_generated)
add_test(
    NAME velin.fixtures.p03.reference
    COMMAND ${CMAKE_COMMAND} -E compare_files
        "${CMAKE_SOURCE_DIR}/fixtures/P03_MANIFEST.tsv"
        "${CMAKE_BINARY_DIR}/fixtures/P03_MANIFEST.tsv"
)
set_tests_properties(velin.fixtures.p03.reference PROPERTIES FIXTURES_REQUIRED p03_generated)
add_test(
    NAME velin.environment.bash
    COMMAND bash -c "source \"$1/scripts/env.sh\" && test \"$VELIN_ROOT\" = \"$1\"" env-test "${CMAKE_SOURCE_DIR}"
)
if(APPLE)
    add_test(
        NAME velin.environment.zsh
        COMMAND zsh -f -c "source \"$1/scripts/env.sh\" && test \"$VELIN_ROOT\" = \"$1\"" env-test "${CMAKE_SOURCE_DIR}"
    )
endif()
target_compile_definitions(velin_qt_integration_test PRIVATE VELIN_SOURCE_DIR="${CMAKE_SOURCE_DIR}")

find_program(VELIN_CARGO_EXECUTABLE NAMES cargo REQUIRED)

set(VELIN_CARGO_TARGET_DIR "${CMAKE_SOURCE_DIR}/build/cargo" CACHE PATH "Cargo target directory")

if(WIN32 AND NOT MINGW)
    set(VELIN_RUST_BRIDGE_LIBRARY_FILENAME "velin_ui_bridge.lib")
else()
    set(VELIN_RUST_BRIDGE_LIBRARY_FILENAME "libvelin_ui_bridge.a")
endif()

# The bridge is always up to date from Cargo's point of view. This avoids a
# separate output-file bookkeeping layer and supports single- and multi-config
# CMake generators. Cargo performs the actual incremental check.
set(VELIN_RUST_BRIDGE_LIBRARY
    "$<IF:$<CONFIG:Debug>,${VELIN_CARGO_TARGET_DIR}/debug/${VELIN_RUST_BRIDGE_LIBRARY_FILENAME},${VELIN_CARGO_TARGET_DIR}/release/${VELIN_RUST_BRIDGE_LIBRARY_FILENAME}>"
)

set(VELIN_RUST_BUILD_ENV "CARGO_TARGET_DIR=${VELIN_CARGO_TARGET_DIR}")
if(APPLE)
    list(APPEND VELIN_RUST_BUILD_ENV
        "MACOSX_DEPLOYMENT_TARGET=${CMAKE_OSX_DEPLOYMENT_TARGET}"
    )
endif()

add_custom_target(velin_rust_ui_bridge_build
    COMMAND
        ${CMAKE_COMMAND} -E env ${VELIN_RUST_BUILD_ENV}
        "${VELIN_CARGO_EXECUTABLE}" build --locked --package velin-ui-bridge
        --profile "$<IF:$<CONFIG:Debug>,dev,release>"
    WORKING_DIRECTORY "${CMAKE_SOURCE_DIR}"
    COMMENT "Building Vélin Rust UI bridge"
    VERBATIM
)

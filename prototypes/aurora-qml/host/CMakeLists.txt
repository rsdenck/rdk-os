cmake_minimum_required(VERSION 3.16)
project(aurora-host LANGUAGES CXX)
set(CMAKE_CXX_STANDARD 17)
set(CMAKE_AUTOMOC ON)
find_package(Qt6 REQUIRED COMPONENTS Gui Qml Quick)
add_executable(aurora-host
  main.cpp
  ../bridge/AuroraBridgeQt.cpp
  ../bridge/AuroraBridgeQt.h
)
set(AURORA_IMAGE_DIR "${CMAKE_CURRENT_SOURCE_DIR}/../../../img")
qt_add_resources(aurora-host "aurora-wallpaper"
  PREFIX "/rdk-aurora"
  BASE "${AURORA_IMAGE_DIR}"
  FILES "${AURORA_IMAGE_DIR}/desktop_fundo.png"
)
target_include_directories(aurora-host PRIVATE ../bridge)
target_compile_definitions(aurora-host PRIVATE AURORA_QML_PATH="${CMAKE_CURRENT_SOURCE_DIR}/../qml/MainBridge.qml")
set(AURORA_CORE_LIBRARY "${CMAKE_CURRENT_SOURCE_DIR}/../core/target/release/libaurora_core.a")
target_link_libraries(aurora-host PRIVATE Qt6::Gui Qt6::Qml Qt6::Quick "${AURORA_CORE_LIBRARY}" pthread dl m)

install(TARGETS aurora-host RUNTIME DESTINATION bin)
install(FILES
  ../qml/MainBridge.qml
  ../qml/AuroraButton.qml
  ../qml/AuroraWallpaper.qml
  ../qml/DockGlyph.qml
  ../qml/LauncherIcon.qml
  ../qml/MousOrb.qml
  DESTINATION share/rdk-aurora/qml
)
install(FILES ../assets/rdk-symbol.png DESTINATION share/rdk-aurora/assets)
